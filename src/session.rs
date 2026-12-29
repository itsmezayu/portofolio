use crate::db::{ApiError, AuthSession, SupabaseClient};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

const COOKIE: &str = "studio_session_v2";

fn same_site(headers: &HeaderMap, method: &Method, site: &str) -> bool {
    // A custom header forces a preflight for cross-origin browser requests.
    // The application does not grant cross-origin access to Studio.
    headers.get("x-studio").is_some_and(|h| h == "1")
        && (method == Method::GET || headers.get(header::ORIGIN).is_some_and(|h| h == site))
        && headers
            .get("sec-fetch-site")
            .is_none_or(|h| h == "same-origin")
}

pub async fn guard(State(db): State<Arc<SupabaseClient>>, req: Request, next: Next) -> Response {
    let mut response = if !same_site(req.headers(), req.method(), &db.site_url) {
        (
            StatusCode::FORBIDDEN,
            "Open Studio at the configured site URL and reload.",
        )
            .into_response()
    } else if db.admin_email.is_none() {
        (StatusCode::SERVICE_UNAVAILABLE, "Studio is not configured.").into_response()
    } else if req.method() == Method::GET && read(req.headers()).is_none() {
        (
            StatusCode::UNAUTHORIZED,
            [("x-studio-session", "missing")],
            "Sign in required.",
        )
            .into_response()
    } else {
        next.run(req).await
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response
}

// Pack the two opaque Supabase values in one cookie so refresh replaces both together.
fn read(headers: &HeaderMap) -> Option<(&str, &str)> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .and_then(|(_, value)| value.split_once('~'))
        .filter(|(access, refresh)| !access.is_empty() && !refresh.is_empty())
}

pub fn access(headers: &HeaderMap) -> Result<&str, ApiError> {
    read(headers)
        .map(|(access, _)| access)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Sign in required.".into()))
}

fn cookie(site: &str, session: Option<&AuthSession>) -> Result<HeaderValue, ApiError> {
    let invalid = || (StatusCode::BAD_GATEWAY, "Invalid session response.".into());
    let (value, age) = match session {
        Some(s) => {
            let refresh = s.refresh_token.as_deref().ok_or_else(invalid)?;
            for part in [s.access_token.as_str(), refresh] {
                if part.is_empty()
                    || !part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_.=".contains(&b))
                {
                    return Err(invalid());
                }
            }
            (format!("{}~{}", s.access_token, refresh), 28800)
        }
        None => (String::new(), 0),
    };
    let secure = if matches!(site, "http://127.0.0.1:8090" | "http://localhost:8090") {
        ""
    } else {
        "; Secure"
    };
    let raw = format!(
        "{COOKIE}={value}; Path=/api/admin; HttpOnly; SameSite=Strict; Max-Age={age}{secure}"
    );
    if raw.len() > 4096 {
        return Err(invalid());
    }
    let mut result = HeaderValue::from_str(&raw).map_err(|_| invalid())?;
    result.set_sensitive(true);
    Ok(result)
}

fn issue(db: &SupabaseClient, session: AuthSession) -> Result<Response, ApiError> {
    let email = session.user.email.as_deref().unwrap_or("").to_lowercase();
    if email.is_empty() || db.admin_email.as_deref() != Some(email.as_str()) {
        return Err((StatusCode::FORBIDDEN, "Studio access denied.".into()));
    }
    Ok((
        [(header::SET_COOKIE, cookie(&db.site_url, Some(&session))?)],
        Json(json!({"ok": true})),
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

pub async fn login(
    State(db): State<Arc<SupabaseClient>>,
    Json(req): Json<LoginRequest>,
) -> Result<Response, ApiError> {
    if req.email.trim().is_empty() || req.password.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Email and password are required.".into(),
        ));
    }
    issue(&db, db.sign_in_password(&req.email, &req.password).await?)
}

pub async fn refresh(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let Some((_, refresh)) = read(&headers) else {
        return Err((StatusCode::UNAUTHORIZED, "Sign in required.".into()));
    };
    match db
        .refresh_session(refresh)
        .await
        .and_then(|session| issue(&db, session))
    {
        Err((code, message))
            if matches!(code, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) =>
        {
            Ok((
                code,
                [(header::SET_COOKIE, cookie(&db.site_url, None)?)],
                message,
            )
                .into_response())
        }
        other => other,
    }
}

pub async fn logout(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let revoked = match read(&headers) {
        Some((token, _)) => db.revoke_session(token).await,
        None => true,
    };
    Ok((
        [(header::SET_COOKIE, cookie(&db.site_url, None)?)],
        Json(json!({"revoked": revoked})),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writes_require_studio_origin_and_header() {
        let site = "https://example.org";
        let mut h = HeaderMap::new();
        assert!(!same_site(&h, &Method::POST, site));
        h.insert("x-studio", HeaderValue::from_static("1"));
        assert!(!same_site(&h, &Method::POST, site));
        h.insert(header::ORIGIN, HeaderValue::from_static(site));
        assert!(same_site(&h, &Method::POST, site));
        assert!(!same_site(&h, &Method::POST, "https://other.example"));
    }
    #[test]
    fn cookie_is_scoped_and_expires_on_logout() {
        let c = cookie("https://example.org", None).unwrap();
        let raw = c.to_str().unwrap();
        for attr in [
            "Path=/api/admin",
            "HttpOnly",
            "Secure",
            "SameSite=Strict",
            "Max-Age=0",
        ] {
            assert!(raw.contains(attr));
        }
        assert!(!raw.contains("Domain="));
    }
}
