use axum::{Router, routing::get};

async fn salud() -> &'static str {
    "ok"
}

pub fn crear_app() -> Router {
    Router::new().route("/salud", get(salud))
}
