use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::assets::AssetSource;
use crate::{DepsFactory, headers, watch, ws};

#[derive(Clone)]
pub(crate) struct AppState {
    pub deps_factory: DepsFactory,
    pub assets: Arc<AssetSource>,
}

pub(crate) fn router(
    deps_factory: DepsFactory,
    assets: AssetSource,
    extra: Option<Router>,
) -> Router {
    let state = AppState {
        deps_factory,
        assets: Arc::new(assets),
    };
    let mut app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/ws", get(ws::upgrade))
        .route("/assets/{*path}", get(asset))
        .route("/icons/{file}", get(icon))
        .route("/{file}", get(root_file))
        .with_state(state);
    if let Some(extra) = extra {
        app = app.merge(extra);
    }
    app.layer(axum::middleware::from_fn(headers::security_headers))
        .layer(axum::middleware::from_fn(watch::requests))
}

async fn index(State(s): State<AppState>) -> Response {
    let deps = (s.deps_factory)();
    let (language, theme) = (*deps.language.borrow(), *deps.theme.borrow());
    s.assets.index(language, theme)
}

async fn asset(State(s): State<AppState>, Path(path): Path<String>) -> Response {
    s.assets.response(&format!("assets/{path}"))
}

async fn root_file(State(s): State<AppState>, Path(file): Path<String>) -> Response {
    s.assets.response(&file)
}

async fn icon(State(s): State<AppState>, Path(file): Path<String>) -> Response {
    let Some(app_id) = file.strip_suffix(".png").map(str::to_string) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let platform = (s.deps_factory)().platform;
    match tokio::task::spawn_blocking(move || platform.icon_png(&app_id)).await {
        Ok(Some(png)) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn health() -> impl IntoResponse {
    axum::Json(serde_json::json!({"ok": true, "version": env!("CARGO_PKG_VERSION")}))
}
