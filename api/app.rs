use axum::{
    Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, patch, post, put},
};
use portfolio::{
    api,
    db::SupabaseClient,
    models::Locale,
    render::{render_404, render_home, render_project_detail, render_sitemap},
};
use std::{env, sync::Arc};
use tower::Layer;
use tower_http::services::ServeDir;

fn html_response(status: StatusCode, body: String, cache: &'static str) -> Response {
    (
        status,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8")),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        Html(body),
    )
        .into_response()
}

async fn page_home_en(State(db): State<Arc<SupabaseClient>>) -> Response {
    let (settings, projects) = tokio::join!(db.fetch_site_settings(), db.fetch_published_projects());
    html_response(
        StatusCode::OK,
        render_home(Locale::En, &settings, &projects, &db.site_url),
        "public, s-maxage=30, stale-while-revalidate=300",
    )
}

async fn page_home_id(State(db): State<Arc<SupabaseClient>>) -> Response {
    let (settings, projects) = tokio::join!(db.fetch_site_settings(), db.fetch_published_projects());
    html_response(
        StatusCode::OK,
        render_home(Locale::Id, &settings, &projects, &db.site_url),
        "public, s-maxage=30, stale-while-revalidate=300",
    )
}

async fn page_project(locale: Locale, db: Arc<SupabaseClient>, slug: String) -> Response {
    let clean = slug.trim_end_matches('/').to_string();
    let (settings, project) = tokio::join!(db.fetch_site_settings(), db.fetch_project_by_slug(&clean));
    match project {
        Some(proj) => html_response(
            StatusCode::OK,
            render_project_detail(locale, &settings, &proj, &db.site_url),
            "public, s-maxage=30, stale-while-revalidate=300",
        ),
        None => html_response(
            StatusCode::NOT_FOUND,
            render_404(locale, &settings, &db.site_url),
            "no-store",
        ),
    }
}

async fn page_project_en(
    State(db): State<Arc<SupabaseClient>>,
    Path(slug): Path<String>,
) -> Response {
    page_project(Locale::En, db, slug).await
}

async fn page_project_id(
    State(db): State<Arc<SupabaseClient>>,
    Path(slug): Path<String>,
) -> Response {
    page_project(Locale::Id, db, slug).await
}

async fn page_robots(State(db): State<Arc<SupabaseClient>>) -> Response {
    let body = format!(
        "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
        db.site_url
    );
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8")),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, s-maxage=3600")),
        ],
        body,
    )
        .into_response()
}

async fn page_sitemap(State(db): State<Arc<SupabaseClient>>) -> Response {
    let projects = db.fetch_published_projects().await;
    let xml = render_sitemap(&db.site_url, &projects);
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/xml; charset=utf-8")),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, s-maxage=300")),
        ],
        xml,
    )
        .into_response()
}

async fn page_fallback(State(db): State<Arc<SupabaseClient>>) -> Response {
    let settings = db.fetch_site_settings().await;
    html_response(
        StatusCode::NOT_FOUND,
        render_404(Locale::En, &settings, &db.site_url),
        "no-store",
    )
}

fn load_local_env() {
    for file in [".env.local", ".env"] {
        if let Ok(content) = std::fs::read_to_string(file) {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = trimmed.split_once('=') {
                    let key = k.trim();
                    let val = v.trim().trim_matches('"').trim_matches('\'');
                    if env::var_os(key).is_none() {
                        // Safe during single-threaded startup before spawning async workers
                        unsafe { env::set_var(key, val) };
                    }
                }
            }
        }
    }
}

fn build_router(state: Arc<SupabaseClient>) -> Router {
    let api_router = Router::new()
        .route("/api/portfolio", get(api::get_public_portfolio))
        .route("/api/contact", post(api::submit_contact))
        .route("/api/admin/login", post(api::admin_login))
        .route("/api/admin/refresh", post(api::admin_refresh))
        .route("/api/admin/bootstrap", get(api::admin_bootstrap))
        .route("/api/admin/settings", put(api::admin_save_settings))
        .route("/api/admin/projects", post(api::admin_create_project))
        .route(
            "/api/admin/projects/{id}",
            put(api::admin_update_project).delete(api::admin_delete_project),
        )
        .route(
            "/api/admin/messages/{id}",
            patch(api::admin_patch_message).delete(api::admin_delete_message),
        )
        .route(
            "/api/admin/upload",
            post(api::admin_upload).layer(DefaultBodyLimit::max(4_500_000)),
        )
        .layer(DefaultBodyLimit::max(262_144));

    Router::new()
        .route("/", get(page_home_en))
        .route("/id", get(page_home_id))
        .route("/id/", get(page_home_id))
        .route("/projects/{slug}", get(page_project_en))
        .route("/projects/{slug}/", get(page_project_en))
        .route("/id/projects/{slug}", get(page_project_id))
        .route("/id/projects/{slug}/", get(page_project_id))
        .route("/robots.txt", get(page_robots))
        .route("/sitemap.xml", get(page_sitemap))
        .merge(api_router)
        .fallback(page_fallback)
        .with_state(state)
}

#[tokio::main]
async fn main() -> Result<(), vercel_runtime::Error> {
    let local = env::args().nth(1).as_deref() == Some("--local");
    if local {
        load_local_env();
    }
    let state = Arc::new(SupabaseClient::from_env());
    let app = build_router(state.clone());

    if local {
        let static_service = ServeDir::new("static").append_index_html_on_directories(true);
        let local_app = Router::new()
            .route("/", get(page_home_en))
            .route("/id", get(page_home_id))
            .route("/id/", get(page_home_id))
            .route("/projects/{slug}", get(page_project_en))
            .route("/projects/{slug}/", get(page_project_en))
            .route("/id/projects/{slug}", get(page_project_id))
            .route("/id/projects/{slug}/", get(page_project_id))
            .route("/robots.txt", get(page_robots))
            .route("/sitemap.xml", get(page_sitemap))
            .route("/api/portfolio", get(api::get_public_portfolio))
            .route("/api/contact", post(api::submit_contact))
            .route("/api/admin/login", post(api::admin_login))
            .route("/api/admin/refresh", post(api::admin_refresh))
            .route("/api/admin/bootstrap", get(api::admin_bootstrap))
            .route("/api/admin/settings", put(api::admin_save_settings))
            .route("/api/admin/projects", post(api::admin_create_project))
            .route(
                "/api/admin/projects/{id}",
                put(api::admin_update_project).delete(api::admin_delete_project),
            )
            .route(
                "/api/admin/messages/{id}",
                patch(api::admin_patch_message).delete(api::admin_delete_message),
            )
            .route(
                "/api/admin/upload",
                post(api::admin_upload).layer(DefaultBodyLimit::max(4_500_000)),
            )
            .with_state(state)
            .fallback_service(static_service);

        let addr = "127.0.0.1:8090";
        let listener = tokio::net::TcpListener::bind(addr).await?;
        println!("Portfolio (Rust + Supabase) -> http://{addr}/");
        println!("Studio CMS                  -> http://{addr}/admin/");
        axum::serve(listener, local_app).await?;
        Ok(())
    } else {
        vercel_runtime::run(vercel_runtime::axum::VercelLayer::new().layer(app)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use portfolio::models::SiteSettings;

    #[test]
    fn share_cards_always_use_the_logo_even_after_a_portrait_change() {
        let mut settings = SiteSettings::fallback();
        settings.portrait_url = "/images/new-portrait.png".into();
        for locale in [Locale::En, Locale::Id] {
            let html = render_home(locale, &settings, &[], "https://example.org/");
            let (head, body) = html.split_once("</head>").unwrap();
            for tag in ["og:image", "twitter:image"] {
                assert!(head.contains(&format!(r#""{tag}" content="https://example.org/images/z-social.png""#)));
            }
            assert!(!head.contains(&settings.portrait_url));
            assert!(body.contains(&settings.portrait_url));
            assert!(body.contains("/images/z-logo.png"));
        }
    }

    #[test]
    fn renders_without_forbidden_case_study_copy() {
        let settings = SiteSettings::fallback();
        for locale in [Locale::En, Locale::Id] {
            let html = render_home(locale, &settings, &[], "https://shahzada-hartanto.vercel.app");
            let lower = html.to_lowercase();
            assert!(!lower.contains("case study"), "English 'case study' found!");
            assert!(!lower.contains("studi kasus"), "Indonesian 'studi kasus' found!");
            assert!(html.contains("Shahzada"));
            assert!(html.contains("contact-form"));
        }
    }

    #[test]
    fn escapes_html_safely() {
        assert_eq!(
            portfolio::render::escape_html(r#"<script>"x"&'y'</script>"#),
            "&lt;script&gt;&quot;x&quot;&amp;&#x27;y&#x27;&lt;/script&gt;"
        );
    }
}
