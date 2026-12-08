use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::assets::AssetSource;
use crate::{DepsFactory, headers, ws};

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
        .route("/{file}", get(root_file))
        .with_state(state);
    if let Some(extra) = extra {
        app = app.merge(extra);
    }
    app.layer(axum::middleware::from_fn(headers::security_headers))
}

async fn index(State(s): State<AppState>) -> Response {
    s.assets.response("index.html")
}

async fn asset(State(s): State<AppState>, Path(path): Path<String>) -> Response {
    s.assets.response(&format!("assets/{path}"))
}

async fn root_file(State(s): State<AppState>, Path(file): Path<String>) -> Response {
    s.assets.response(&file)
}

async fn health() -> impl IntoResponse {
    axum::Json(serde_json::json!({"ok": true, "version": env!("CARGO_PKG_VERSION")}))
}
