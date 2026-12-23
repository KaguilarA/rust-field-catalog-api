use crate::controllers::system::controller;
use axum::{Router, routing::get};
pub fn router<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/health", get(controller::health))
        .route("/openapi.json", get(controller::openapi))
}
