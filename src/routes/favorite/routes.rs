use crate::controllers::favorite::controller;
use axum::{
    Router,
    routing::{get, put},
};
use sqlx::SqlitePool;
pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/favorites", get(controller::list))
        .route(
            "/favorites/{id}",
            put(controller::save).delete(controller::remove),
        )
}
