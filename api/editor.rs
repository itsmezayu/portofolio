use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, HeaderValue, StatusCode as Code, header},
    routing::post,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{env, path::Path, sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use tokio::{fs, process::Command, sync::Mutex};
use tower::Layer;
use tower_http::{
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};

type Fail = (Code, &'static str);
const INVALID: Fail = (
    Code::UNPROCESSABLE_ENTITY,
    "Check the document fields and CTA destination.",
);
const UNAVAILABLE: Fail = (
    Code::SERVICE_UNAVAILABLE,
    "The editor is not configured on this server.",
);
const STORAGE: Fail = (
    Code::BAD_GATEWAY,
    "Could not read or save the source. Check the repository and build logs.",
);
const CONFLICT: Fail = (
    Code::CONFLICT,
    "Content has changed. Reload the document before saving.",
);
const SLOTS: &[&str] = &[
    "home",
    "crow-islands",
    "crow-ticketing",
    "campus-track",
    "ruang-fasilkom",
    "genshin-store",
];
const IMAGES: &[&str] = &[
    "islands", "cms", "news", "pass", "checkin", "campus", "import", "ruang", "form", "date",
    "store", "cart",
];

struct Editor {
    local: bool,
    key: String,
    lock: Mutex<()>,
    client: reqwest::Client,
}
#[derive(Deserialize)]
struct Input {
    page: String,
    lang: String,
    changes: Option<Value>,
    revision: Option<String>,
}

fn filename(page: &str, lang: &str) -> Result<String, Fail> {
    if !SLOTS.contains(&page) || !matches!(lang, "en" | "id") {
        return Err(INVALID);
    }
    let stem = if page == "home" {
        "_index".into()
    } else {
        format!("projects/{page}")
    };
    Ok(format!(
        "content/{stem}{}.md",
        if lang == "id" { ".id" } else { "" }
    ))
}

fn parse(raw: &str) -> Result<Value, Fail> {
    let clean = raw.replace("\r\n", "\n");
    let (front, body) = clean
        .strip_prefix("+++\n")
        .and_then(|x| x.split_once("\n+++"))
        .ok_or(STORAGE)?;
    let mut doc: Value = toml::from_str(front).map_err(|_| STORAGE)?;
    doc["body"] = json!(body.trim());
    Ok(doc)
}
fn serialize(doc: &Value) -> Result<String, Fail> {
    let mut meta = doc.clone();
    let body = meta
        .as_object_mut()
        .ok_or(INVALID)?
        .remove("body")
        .ok_or(INVALID)?;
    let front = toml::to_string_pretty(&meta).map_err(|_| INVALID)?;
    Ok(format!(
        "+++\n{front}+++\n{}\n",
        body.as_str().ok_or(INVALID)?
    ))
}

// The browser may update copy, but cannot supply file paths, markup or template settings.
fn update(doc: &mut Value, changes: &Value, home: bool) -> Result<(), Fail> {
    for (path, value) in changes.as_object().ok_or(INVALID)? {
        let text = value.as_str().ok_or(INVALID)?.trim();
        let parts: Vec<_> = path.split('/').collect();
        let limit = match parts.as_slice() {
            ["description"] => 500,
            ["title"] if !home => 80,
            ["body"] if !home => 5000,
            ["extra", "cta"] if home => 32,
            ["extra", "destination"] if home => {
                if !matches!(text, "#proyek" | "#tentang" | "#kontak")
                    && !(text.starts_with("https://")
                        && reqwest::Url::parse(text).is_ok_and(|u| {
                            u.has_host() && u.username().is_empty() && u.password().is_none()
                        }))
                {
                    return Err(INVALID);
                }
                512
            }
            ["extra", "bio" | "contact" | "interests" | "lead"] if home => 600,
            ["extra", "role" | "category" | "period" | "status"] => 110,
            ["extra", "contribution"] => 1800,
            ["extra", "screens", _, "title" | "caption" | "alt"] => 500,
            ["extra", "screens", _, "file"] if IMAGES.contains(&text) => 30,
            _ => return Err(INVALID),
        };
        if text.is_empty()
            || text.chars().count() > limit
            || text.contains(['<', '>', '\r', '\0'])
            || (path == "body" && (text.contains(['[', ']', '{', '}']) || text.contains("+++")))
        {
            return Err(INVALID);
        }
        let field = doc.pointer_mut(&format!("/{path}")).ok_or(INVALID)?;
        if !field.is_string() {
            return Err(INVALID);
        }
        *field = json!(text);
    }
    Ok(())
}

impl Editor {
    fn github(&self, file: &str, method: reqwest::Method) -> Result<reqwest::RequestBuilder, Fail> {
        let repo = env::var("PORTFOLIO_REPO").map_err(|_| UNAVAILABLE)?;
        let token = env::var("PORTFOLIO_TOKEN").map_err(|_| UNAVAILABLE)?;
        Ok(self
            .client
            .request(
                method,
                format!("https://api.github.com/repos/{repo}/contents/{file}"),
            )
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json"))
    }
    async fn source(&self, file: &str) -> Result<(String, String), Fail> {
        if self.local {
            let raw = fs::read_to_string(file).await.map_err(|_| STORAGE)?;
            let rev = STANDARD.encode(raw.as_bytes());
            return Ok((raw, rev));
        }
        let response: Value = self
            .github(file, reqwest::Method::GET)?
            .query(&[("ref", "main")])
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| STORAGE)?
            .json()
            .await
            .map_err(|_| STORAGE)?;
        let bytes = STANDARD
            .decode(
                response["content"]
                    .as_str()
                    .ok_or(STORAGE)?
                    .replace('\n', ""),
            )
            .map_err(|_| STORAGE)?;
        Ok((
            String::from_utf8(bytes).map_err(|_| STORAGE)?,
            response["sha"].as_str().ok_or(STORAGE)?.into(),
        ))
    }
    async fn save(&self, file: &str, old: &str, rev: &str, raw: &str) -> Result<String, Fail> {
        if self.local {
            let zola = if Path::new(".tools/zola.exe").exists() {
                ".tools/zola.exe"
            } else {
                "zola"
            };
            let build = || async {
                Command::new(zola)
                    .arg("build")
                    .status()
                    .await
                    .is_ok_and(|s| s.success())
            };
            let next = format!("{file}.next");
            fs::write(&next, raw).await.map_err(|_| STORAGE)?;
            fs::rename(&next, file).await.map_err(|_| STORAGE)?;
            if !build().await {
                fs::write(file, old).await.map_err(|_| STORAGE)?;
                build().await;
                return Err(STORAGE);
            }
            return Ok(STANDARD.encode(raw.as_bytes()));
        }
        let result=self.github(file,reqwest::Method::PUT)?.json(&json!({
            "branch":"main","message":format!("Edit {file} in portfolio studio"),"content":STANDARD.encode(raw),"sha":rev
        })).send().await.map_err(|_|STORAGE)?;
        if result.status() == Code::CONFLICT {
            return Err(CONFLICT);
        }
        let output: Value = result
            .error_for_status()
            .map_err(|_| STORAGE)?
            .json()
            .await
            .map_err(|_| STORAGE)?;
        Ok(output["content"]["sha"].as_str().ok_or(STORAGE)?.into())
    }
}

async fn edit(
    State(editor): State<Arc<Editor>>,
    headers: HeaderMap,
    Json(req): Json<Input>,
) -> Result<Json<Value>, Fail> {
    if editor.key.len() < 32 {
        return Err(UNAVAILABLE);
    }
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .unwrap_or("");
    if !bool::from(auth.as_bytes().ct_eq(editor.key.as_bytes())) {
        return Err((Code::UNAUTHORIZED, "Invalid editor key."));
    }
    let file = filename(&req.page, &req.lang)?;
    let _guard = editor.lock.lock().await;
    let (raw, mut revision) = editor.source(&file).await?;
    let mut doc = parse(&raw)?;
    if let Some(changes) = req.changes {
        if req.revision.as_ref() != Some(&revision) {
            return Err(CONFLICT);
        }
        update(&mut doc, &changes, req.page == "home")?;
        let next = serialize(&doc)?;
        revision = editor.save(&file, &raw, &revision, &next).await?;
    }
    Ok(Json(
        json!({"document":doc,"revision":revision,"local":editor.local,"images":IMAGES}),
    ))
}

#[tokio::main]
async fn main() -> Result<(), vercel_runtime::Error> {
    let local = env::args().nth(1).as_deref() == Some("--local");
    let key = if local {
        let home = env::var_os("LOCALAPPDATA")
            .or_else(|| env::var_os("HOME"))
            .ok_or("No user directory")?;
        let dir = Path::new(&home).join("ZayuPortfolio");
        fs::create_dir_all(&dir).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).await?;
        }
        println!("Local editor key in {}", dir.display());
        let path = dir.join("editor-key.txt");
        if !path.exists() {
            use rand::distr::{Alphanumeric, SampleString};
            let key = Alphanumeric.sample_string(&mut rand::rng(), 48);
            fs::write(&path, key).await?;
        }
        fs::read_to_string(path).await?.trim().to_owned()
    } else {
        env::var("PORTFOLIO_ADMIN_KEY").unwrap_or_default()
    };
    let state = Arc::new(Editor {
        local,
        key,
        lock: Mutex::new(()),
        client: reqwest::Client::builder()
            .user_agent("ZayuPortfolio")
            .timeout(Duration::from_secs(15))
            .build()?,
    });
    let app = Router::new()
        .route("/api/editor", post(edit))
        .with_state(state)
        .layer(DefaultBodyLimit::max(65536))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ));
    if local {
        let site = ServeDir::new("public").not_found_service(ServeFile::new("public/404.html"));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
        println!("Portfolio studio http://127.0.0.1:8090/admin/");
        axum::serve(listener, app.fallback_service(site)).await?;
        Ok(())
    } else {
        vercel_runtime::run(vercel_runtime::axum::VercelLayer::new().layer(app)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for page in SLOTS {
            for language in ["en", "id"] {
                let raw = std::fs::read_to_string(filename(page, language).unwrap()).unwrap();
                let data = parse(&raw).unwrap();
                assert_eq!(data, parse(&serialize(&data).unwrap()).unwrap());
            }
        }
    }
    #[test]
    fn edit_copy() {
        let mut doc = json!({"extra":{"cta":"View projects","destination":"#proyek"}});
        update(
            &mut doc,
            &json!({"extra/cta":"Contact me","extra/destination":"#kontak"}),
            true,
        )
        .unwrap();
        assert_eq!(doc["extra"]["destination"], "#kontak");
    }
}
