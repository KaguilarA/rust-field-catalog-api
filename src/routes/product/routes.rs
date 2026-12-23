use crate::controllers::product::controller;
use axum::{Router, routing::get};
use sqlx::SqlitePool;
pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/products", get(controller::list).post(controller::create))
        .route("/products/search", get(controller::list))
        .route(
            "/products/{id}",
            get(controller::find)
                .put(controller::replace)
                .delete(controller::delete),
        )
}
