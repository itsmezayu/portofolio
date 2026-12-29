use crate::models::{ContactMessage, Project, ProjectInput, SiteSettings};
use axum::http::StatusCode;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

pub type ApiError = (StatusCode, String);

// Only an authentication rejection should end the browser's current session.
fn auth_failure(status: StatusCode, rejection: &str) -> ApiError {
    match status.as_u16() {
        400 | 401 | 403 | 422 => (StatusCode::UNAUTHORIZED, rejection.into()),
        429 => (StatusCode::TOO_MANY_REQUESTS, "Too many requests. Try again shortly.".into()),
        _ => (StatusCode::BAD_GATEWAY, "Authentication service unavailable.".into()),
    }
}

#[test]
fn temporary_auth_failures_do_not_invalidate_sessions() {
    for code in [StatusCode::BAD_REQUEST, StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
        assert_eq!(auth_failure(code, "expired").0, StatusCode::UNAUTHORIZED);
    }
    for code in [StatusCode::BAD_GATEWAY, StatusCode::SERVICE_UNAVAILABLE, StatusCode::TOO_MANY_REQUESTS] {
        assert_ne!(auth_failure(code, "expired").0, StatusCode::UNAUTHORIZED);
    }
}

#[derive(Clone)]
pub struct SupabaseClient {
    pub url: String,
    pub key: String,
    pub site_url: String,
    pub admin_email: Option<String>,
    pub http: Client,
}

#[derive(Deserialize)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    pub user: AuthUser,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub email: Option<String>,
}

impl SupabaseClient {
    pub fn from_env() -> Self {
        let url = std::env::var("SUPABASE_URL")
            .or_else(|_| std::env::var("NEXT_PUBLIC_SUPABASE_URL"))
            .unwrap_or_default()
            .trim_end_matches('/')
            .to_string();
        let key = std::env::var("SUPABASE_PUBLISHABLE_KEY")
            .or_else(|_| std::env::var("SUPABASE_ANON_KEY"))
            .or_else(|_| std::env::var("NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let site_url = std::env::var("SITE_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                std::env::var("VERCEL_PROJECT_PRODUCTION_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .map(|u| format!("https://{u}"))
            })
            .or_else(|| {
                std::env::var("VERCEL_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .map(|u| format!("https://{u}"))
            })
            .unwrap_or_else(|| "http://127.0.0.1:8090".to_string())
            .trim_end_matches('/')
            .to_string();
        let admin_email = std::env::var("ADMIN_EMAIL")
            .ok()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let http = Client::builder()
            .user_agent("ZayuPortfolio-Rust/2.0")
            .timeout(Duration::from_secs(15))
            .build()
            .expect("HTTP client should initialize");

        Self {
            url,
            key,
            site_url,
            admin_email,
            http,
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.url.is_empty() && !self.key.is_empty()
    }

    fn require_configured(&self) -> Result<(), ApiError> {
        if !self.is_configured() {
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                "Supabase environment variables (SUPABASE_URL, SUPABASE_PUBLISHABLE_KEY) are not configured.".into(),
            ));
        }
        Ok(())
    }

    fn rest_url(&self, path: &str) -> String {
        format!("{}/rest/v1/{}", self.url, path.trim_start_matches('/'))
    }

    fn auth_headers(&self, token: Option<&str>) -> Vec<(&'static str, String)> {
        let mut h = vec![("apikey", self.key.clone())];
        if let Some(jwt) = token {
            h.push(("Authorization", format!("Bearer {jwt}")));
        } else if self.key.starts_with("eyJ") {
            h.push(("Authorization", format!("Bearer {}", self.key)));
        }
        h
    }

    fn apply_headers(
        &self,
        mut req: reqwest::RequestBuilder,
        token: Option<&str>,
    ) -> reqwest::RequestBuilder {
        for (k, v) in self.auth_headers(token) {
            req = req.header(k, v);
        }
        req
    }

    // ---------- Public Reads ----------

    pub async fn fetch_site_settings(&self) -> SiteSettings {
        if !self.is_configured() {
            return SiteSettings::fallback();
        }
        let req = self.apply_headers(
            self.http
                .get(self.rest_url("site_settings"))
                .query(&[("id", "eq.main"), ("select", "*")]),
            None,
        );
        match req.send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(mut rows) = resp.json::<Vec<SiteSettings>>().await {
                    if let Some(first) = rows.pop() {
                        return first;
                    }
                }
            }
            _ => {}
        }
        SiteSettings::fallback()
    }

    pub async fn fetch_published_projects(&self) -> Vec<Project> {
        if !self.is_configured() {
            return Vec::new();
        }
        let req = self.apply_headers(
            self.http.get(self.rest_url("projects")).query(&[
                ("published", "eq.true"),
                ("select", "*"),
                ("order", "featured.desc,sort_order.asc,created_at.desc"),
            ]),
            None,
        );
        match req.send().await {
            Ok(resp) if resp.status().is_success() => {
                resp.json::<Vec<Project>>().await.unwrap_or_default()
            }
            _ => Vec::new(),
        }
    }

    pub async fn fetch_project_by_slug(&self, slug: &str) -> Option<Project> {
        if !self.is_configured() || !is_valid_slug(slug) {
            return None;
        }
        let slug_filter = format!("eq.{slug}");
        let req = self.apply_headers(
            self.http.get(self.rest_url("projects")).query(&[
                ("slug", slug_filter.as_str()),
                ("published", "eq.true"),
                ("select", "*"),
                ("limit", "1"),
            ]),
            None,
        );
        match req.send().await {
            Ok(resp) if resp.status().is_success() => resp
                .json::<Vec<Project>>()
                .await
                .ok()
                .and_then(|mut rows| rows.pop()),
            _ => None,
        }
    }

    // ---------- Public Contact Submission ----------

    pub async fn insert_contact_message(
        &self,
        name: &str,
        email: &str,
        topic: &str,
        message: &str,
    ) -> Result<(), ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .post(self.rest_url("contact_messages"))
                    .header("Prefer", "return=minimal")
                    .json(&json!({
                        "name": name,
                        "email": email,
                        "topic": topic,
                        "message": message,
                    })),
                None,
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to reach database.".into()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err((
                StatusCode::BAD_GATEWAY,
                format!("Could not save message ({status}): {}", truncate(&body, 160)),
            ));
        }
        Ok(())
    }

    // ---------- Supabase Auth ----------

    pub async fn sign_in_password(&self, email: &str, password: &str) -> Result<AuthSession, ApiError> {
        self.require_configured()?;
        if let Some(allowed) = &self.admin_email {
            if email.trim().to_lowercase() != *allowed {
                return Err((StatusCode::UNAUTHORIZED, "Invalid credentials.".into()));
            }
        }
        let resp = self
            .http
            .post(format!("{}/auth/v1/token?grant_type=password", self.url))
            .header("apikey", &self.key)
            .json(&json!({ "email": email.trim(), "password": password }))
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Authentication service unavailable.".into()))?;

        if !resp.status().is_success() {
            return Err(auth_failure(resp.status(), "Invalid credentials."));
        }

        let session = resp
            .json::<AuthSession>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Invalid auth response.".into()))?;

        if let Some(allowed) = &self.admin_email {
            let actual = session
                .user
                .email
                .as_deref()
                .unwrap_or("")
                .to_lowercase();
            if actual != *allowed {
                return Err((StatusCode::UNAUTHORIZED, "Invalid credentials.".into()));
            }
        }
        Ok(session)
    }

    pub async fn revoke_session(&self, token: &str) -> bool {
        self.http.post(format!("{}/auth/v1/logout?scope=local", self.url))
            .header("apikey", &self.key)
            .bearer_auth(token)
            .send().await.is_ok_and(|r| r.status().is_success())
    }

    pub async fn refresh_session(&self, refresh_token: &str) -> Result<AuthSession, ApiError> {
        self.require_configured()?;
        let resp = self
            .http
            .post(format!("{}/auth/v1/token?grant_type=refresh_token", self.url))
            .header("apikey", &self.key)
            .json(&json!({ "refresh_token": refresh_token }))
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Could not reach Supabase Auth.".into()))?;

        if !resp.status().is_success() {
            return Err(auth_failure(resp.status(), "Session expired. Please sign in again."));
        }
        resp.json::<AuthSession>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Invalid refresh response.".into()))
    }

    pub async fn verify_admin_token(&self, token: &str) -> Result<AuthUser, ApiError> {
        self.require_configured()?;
        if token.trim().is_empty() {
            return Err((StatusCode::UNAUTHORIZED, "Missing authorization token.".into()));
        }
        let resp = self
            .http
            .get(format!("{}/auth/v1/user", self.url))
            .header("apikey", &self.key)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Could not verify session.".into()))?;

        if !resp.status().is_success() {
            return Err(auth_failure(resp.status(), "Invalid or expired session."));
        }
        let user = resp
            .json::<AuthUser>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Invalid user payload.".into()))?;

        if let Some(allowed) = &self.admin_email {
            let actual = user.email.as_deref().unwrap_or("").to_lowercase();
            if actual != *allowed {
                return Err((StatusCode::FORBIDDEN, "Not authorized for studio access.".into()));
            }
        }
        Ok(user)
    }

    // ---------- Admin Authenticated Reads & Writes ----------

    pub async fn admin_fetch_all_projects(&self, token: &str) -> Result<Vec<Project>, ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http.get(self.rest_url("projects")).query(&[
                    ("select", "*"),
                    ("order", "sort_order.asc,created_at.desc,id.asc"),
                ]),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Database read failed.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        resp.json::<Vec<Project>>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to parse projects.".into()))
    }

    pub async fn admin_fetch_messages(&self, token: &str) -> Result<Vec<ContactMessage>, ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http.get(self.rest_url("contact_messages")).query(&[
                    ("select", "*"),
                    ("order", "created_at.desc"),
                    ("limit", "100"),
                ]),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Database read failed.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        resp.json::<Vec<ContactMessage>>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to parse messages.".into()))
    }

    pub async fn admin_update_settings(
        &self,
        token: &str,
        settings: &SiteSettings,
    ) -> Result<SiteSettings, ApiError> {
        self.require_configured()?;
        let mut payload = serde_json::to_value(settings)
            .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid settings payload.".into()))?;
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("id".into(), json!("main"));
            obj.remove("updated_at");
        }
        let resp = self
            .apply_headers(
                self.http
                    .patch(self.rest_url("site_settings"))
                    .query(&[("id", "eq.main")])
                    .header("Prefer", "return=representation")
                    .json(&payload),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to save settings.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        let mut rows = resp
            .json::<Vec<SiteSettings>>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to parse saved settings.".into()))?;
        rows.pop()
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Settings row not found.".into()))
    }

    pub async fn admin_create_project(
        &self,
        token: &str,
        input: &ProjectInput,
    ) -> Result<Project, ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .post(self.rest_url("projects"))
                    .header("Prefer", "return=representation")
                    .json(input),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to create project.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        let mut rows = resp
            .json::<Vec<Project>>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to parse created project.".into()))?;
        rows.pop()
            .ok_or_else(|| (StatusCode::BAD_GATEWAY, "No project returned.".into()))
    }

    pub async fn admin_update_project(
        &self,
        token: &str,
        id: &str,
        input: &ProjectInput,
    ) -> Result<Project, ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .patch(self.rest_url("projects"))
                    .query(&[("id", &format!("eq.{id}"))])
                    .header("Prefer", "return=representation")
                    .json(input),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to update project.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        let mut rows = resp
            .json::<Vec<Project>>()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to parse updated project.".into()))?;
        rows.pop()
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Project not found.".into()))
    }

    pub async fn admin_delete_project(&self, token: &str, id: &str) -> Result<(), ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .delete(self.rest_url("projects"))
                    .query(&[("id", &format!("eq.{id}"))]),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to delete project.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        Ok(())
    }

    pub async fn admin_update_message_read(
        &self,
        token: &str,
        id: &str,
        read: bool,
    ) -> Result<(), ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .patch(self.rest_url("contact_messages"))
                    .query(&[("id", &format!("eq.{id}"))])
                    .json(&json!({ "read": read })),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to update message.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        Ok(())
    }

    pub async fn admin_delete_message(&self, token: &str, id: &str) -> Result<(), ApiError> {
        self.require_configured()?;
        let resp = self
            .apply_headers(
                self.http
                    .delete(self.rest_url("contact_messages"))
                    .query(&[("id", &format!("eq.{id}"))]),
                Some(token),
            )
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Failed to delete message.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }
        Ok(())
    }

    pub async fn admin_upload_media(
        &self,
        token: &str,
        object_path: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<String, ApiError> {
        self.require_configured()?;
        let clean_path = object_path.trim_start_matches('/');
        let upload_url = format!("{}/storage/v1/object/portfolio-media/{clean_path}", self.url);
        let resp = self
            .http
            .post(&upload_url)
            .header("apikey", &self.key)
            .bearer_auth(token)
            .header("Content-Type", content_type)
            .header("x-upsert", "true")
            .body(bytes)
            .send()
            .await
            .map_err(|_| (StatusCode::BAD_GATEWAY, "Upload request failed.".into()))?;

        if !resp.status().is_success() {
            return Err(map_supabase_err(resp).await);
        }

        Ok(format!(
            "{}/storage/v1/object/public/portfolio-media/{clean_path}",
            self.url
        ))
    }
}

async fn map_supabase_err(resp: reqwest::Response) -> ApiError {
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    let msg = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|v| {
            v["message"]
                .as_str()
                .or_else(|| v["error_description"].as_str())
                .or_else(|| v["error"].as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| truncate(&body, 180));

    let code = match status.as_u16() {
        401 => StatusCode::UNAUTHORIZED,
        403 => StatusCode::FORBIDDEN,
        404 => StatusCode::NOT_FOUND,
        409 => StatusCode::CONFLICT,
        400 | 422 => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::BAD_GATEWAY,
    };
    (code, msg)
}

pub fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 64
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}

pub fn is_valid_uuid(id: &str) -> bool {
    id.len() == 36
        && id
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn truncate(s: &str, max: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max {
        trimmed.to_string()
    } else {
        format!("{}...", trimmed.chars().take(max).collect::<String>())
    }
}
