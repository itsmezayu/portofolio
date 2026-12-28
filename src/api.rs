use crate::db::{ApiError, SupabaseClient, is_valid_slug, is_valid_uuid};
use crate::models::{ContactSubmission, ProjectInput, SiteSettings};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const BUILTIN_IMAGES: &[&str] = &[
    "/images/islands.webp",
    "/images/news.webp",
    "/images/crow-cms-dash.webp",
    "/images/crow-cms-create.webp",
    "/images/cms.webp",
    "/images/pass.webp",
    "/images/ticketing-dash.webp",
    "/images/ticketing-import.webp",
    "/images/checkin.webp",
    "/images/campus.webp",
    "/images/import.webp",
    "/images/campus-dist.webp",
    "/images/campus-users.webp",
    "/images/ruang.webp",
    "/images/date.webp",
    "/images/form.webp",
    "/images/ruang-notif.webp",
    "/images/genshin-home.webp",
    "/images/store.webp",
    "/images/genshin-detail.webp",
    "/images/cart.webp",
    "/images/genshin-checkout.webp",
    "/images/shahzada-880.webp",
];

fn extract_bearer(headers: &HeaderMap) -> Result<&str, ApiError> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Sign in required.".into()))
}

// ---------- Public JSON Endpoints ----------

pub async fn get_public_portfolio(State(db): State<Arc<SupabaseClient>>) -> Json<Value> {
    let (settings, projects) = tokio::join!(db.fetch_site_settings(), db.fetch_published_projects());
    Json(json!({
        "settings": settings,
        "projects": projects,
    }))
}

pub async fn submit_contact(
    State(db): State<Arc<SupabaseClient>>,
    Json(input): Json<ContactSubmission>,
) -> Result<Json<Value>, ApiError> {
    // Silent honeypot trap for bots
    if !input.website.trim().is_empty() {
        return Ok(Json(json!({ "ok": true })));
    }

    let name = input.name.trim();
    let email = input.email.trim();
    let topic = if input.topic.trim().is_empty() {
        "General Inquiry"
    } else {
        input.topic.trim()
    };
    let message = input.message.trim();

    if name.is_empty() || name.chars().count() > 120 {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "Please enter a valid name.".into()));
    }
    if email.len() < 5 || email.len() > 160 || !email.contains('@') || !email.contains('.') {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "Please enter a valid email address.".into()));
    }
    if message.chars().count() < 4 || message.chars().count() > 4000 {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Message must be between 4 and 4000 characters.".into(),
        ));
    }

    db.insert_contact_message(name, email, topic, message).await?;
    Ok(Json(json!({ "ok": true })))
}

// ---------- Admin Auth Endpoints ----------

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

pub async fn admin_login(
    State(db): State<Arc<SupabaseClient>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<Value>, ApiError> {
    if req.email.trim().is_empty() || req.password.is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Email and password are required.".into(),
        ));
    }
    let session = db.sign_in_password(&req.email, &req.password).await?;
    Ok(Json(json!(session)))
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub async fn admin_refresh(
    State(db): State<Arc<SupabaseClient>>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<Value>, ApiError> {
    let session = db.refresh_session(&req.refresh_token).await?;
    Ok(Json(json!(session)))
}

// ---------- Admin Studio Endpoints ----------

pub async fn admin_bootstrap(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    let user = db.verify_admin_token(token).await?;
    let (settings, projects, messages) = tokio::join!(
        db.fetch_site_settings(),
        db.admin_fetch_all_projects(token),
        db.admin_fetch_messages(token),
    );
    Ok(Json(json!({
        "user": user,
        "settings": settings,
        "projects": projects?,
        "messages": messages?,
        "builtin_images": BUILTIN_IMAGES,
    })))
}

pub async fn admin_save_settings(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Json(settings): Json<SiteSettings>,
) -> Result<Json<SiteSettings>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;

    if settings.site_name.trim().is_empty() || settings.brand_mark.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Site name and brand mark cannot be empty.".into(),
        ));
    }
    validate_safe_link(&settings.cta_href, true)?;
    validate_safe_link(&settings.github_url, false)?;
    validate_safe_link(&settings.linkedin_url, false)?;
    validate_safe_link(&settings.instagram_url, false)?;

    let saved = db.admin_update_settings(token, &settings).await?;
    Ok(Json(saved))
}

pub async fn admin_create_project(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Json(mut input): Json<ProjectInput>,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;
    validate_project_input(&mut input)?;
    let created = db.admin_create_project(token, &input).await?;
    Ok(Json(json!(created)))
}

pub async fn admin_update_project(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(mut input): Json<ProjectInput>,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;
    if !is_valid_uuid(&id) {
        return Err((StatusCode::BAD_REQUEST, "Invalid project id.".into()));
    }
    validate_project_input(&mut input)?;
    let updated = db.admin_update_project(token, &id, &input).await?;
    Ok(Json(json!(updated)))
}

pub async fn admin_delete_project(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;
    if !is_valid_uuid(&id) {
        return Err((StatusCode::BAD_REQUEST, "Invalid project id.".into()));
    }
    db.admin_delete_project(token, &id).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct MessagePatch {
    pub read: bool,
}

pub async fn admin_patch_message(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<MessagePatch>,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;
    if !is_valid_uuid(&id) {
        return Err((StatusCode::BAD_REQUEST, "Invalid message id.".into()));
    }
    db.admin_update_message_read(token, &id, body.read).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn admin_delete_message(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;
    if !is_valid_uuid(&id) {
        return Err((StatusCode::BAD_REQUEST, "Invalid message id.".into()));
    }
    db.admin_delete_message(token, &id).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct UploadQuery {
    pub filename: String,
    #[serde(default)]
    pub folder: Option<String>,
}

pub async fn admin_upload(
    State(db): State<Arc<SupabaseClient>>,
    headers: HeaderMap,
    Query(query): Query<UploadQuery>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let token = extract_bearer(&headers)?;
    db.verify_admin_token(token).await?;

    if body.is_empty() || body.len() > 4 * 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "File must be under 4 MB.".into(),
        ));
    }

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");

    let ext = match content_type {
        "image/webp" => "webp",
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/avif" => "avif",
        "application/pdf" => "pdf",
        _ => {
            return Err((
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Only WebP, PNG, JPG, AVIF images or PDF files are allowed.".into(),
            ));
        }
    };

    let folder = match query.folder.as_deref() {
        Some("cv") => "cv",
        Some("profile") => "profile",
        _ => "screens",
    };

    let stem: String = query
        .filename
        .rsplit('.')
        .last()
        .unwrap_or("asset")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(40)
        .collect();
    let stem = if stem.is_empty() { "asset" } else { &stem };
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let object_path = format!("{folder}/{stem}-{ts}.{ext}");
    let public_url = db
        .admin_upload_media(token, &object_path, content_type, body.to_vec())
        .await?;

    Ok(Json(json!({ "url": public_url, "path": object_path })))
}

fn validate_project_input(input: &mut ProjectInput) -> Result<(), ApiError> {
    input.slug = input.slug.trim().to_lowercase();
    if !is_valid_slug(&input.slug) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Slug must contain only lowercase letters, numbers, and hyphens.".into(),
        ));
    }
    if input.title_en.trim().is_empty() || input.title_id.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Both English and Indonesian titles are required.".into(),
        ));
    }
    if input.description_en.trim().is_empty() || input.description_id.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Both English and Indonesian descriptions are required.".into(),
        ));
    }
    if input.category_en.trim().is_empty() || input.category_id.trim().is_empty() {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Both English and Indonesian categories are required.".into(),
        ));
    }
    if let Some(repo) = &input.repo_url {
        if !repo.trim().is_empty() {
            validate_safe_link(repo, false)?;
        }
    }
    if let Some(live) = &input.live_url {
        if !live.trim().is_empty() {
            validate_safe_link(live, false)?;
        }
    }
    Ok(())
}

pub fn validate_safe_link(link: &str, allow_anchor: bool) -> Result<(), ApiError> {
    let trimmed = link.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if allow_anchor && trimmed.starts_with('#') && trimmed.len() > 1 {
        return Ok(());
    }
    if trimmed.starts_with('/') && !trimmed.starts_with("//") {
        return Ok(());
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return Ok(());
    }
    Err((
        StatusCode::UNPROCESSABLE_ENTITY,
        format!("Invalid URL: {trimmed}"),
    ))
}
