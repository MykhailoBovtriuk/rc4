use std::borrow::Cow;
use std::path::PathBuf;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use rc4_proto::{Language, Theme};

const INDEX: &str = "index.html";

#[derive(rust_embed::Embed)]
#[folder = "../../apps/remote/dist"]
#[allow_missing = true]
struct Embedded;

#[derive(Debug, Clone)]
pub enum AssetSource {
    Embedded,
    Dir(PathBuf),
}

impl AssetSource {
    fn load(&self, path: &str) -> Option<Cow<'static, [u8]>> {
        if !is_safe(path) {
            return None;
        }
        match self {
            Self::Embedded => Embedded::get(path).map(|f| f.data),
            Self::Dir(dir) => std::fs::read(dir.join(path)).ok().map(Cow::Owned),
        }
    }

    /// The page says which language to speak and which theme to wear, so that even its first screen, shown before the
    /// phone connects, matches the computer.
    pub fn index(&self, language: Language, theme: Theme) -> Response {
        let page = self.load(INDEX).map(|body| {
            let html = String::from_utf8_lossy(&body);
            // On the Home Screen iOS writes white over a translucent bar, unreadable on light.
            let html = match theme {
                Theme::Dark => html,
                Theme::Light => html.replacen("black-translucent", "default", 1).into(),
            };
            html.replacen(
                "<html lang=\"en\" data-theme=\"dark\">",
                &format!(
                    "<html lang=\"{}\" data-theme=\"{}\">",
                    language.tag(),
                    theme.tag()
                ),
                1,
            )
            .into_bytes()
        });
        reply(INDEX, page)
    }

    pub fn response(&self, path: &str) -> Response {
        reply(path, self.load(path).map(Cow::into_owned))
    }
}

fn reply(path: &str, body: Option<Vec<u8>>) -> Response {
    let Some(body) = body else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut res = (StatusCode::OK, body).into_response();
    let h = res.headers_mut();
    h.insert(CONTENT_TYPE, HeaderValue::from_static(content_type(path)));
    if path == INDEX {
        h.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}

fn is_safe(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\\')
        && path
            .split('/')
            .all(|seg| !seg.is_empty() && !seg.starts_with('.'))
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
