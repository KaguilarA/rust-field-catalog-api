use axum::{Router, http::HeaderValue};
use sqlx::SqlitePool;

pub fn app(pool: SqlitePool, origin: HeaderValue) -> Router {
    crate::routes::system::routes::router()
        .merge(crate::routes::product::routes::router())
        .merge(crate::routes::favorite::routes::router())
        .fallback(crate::controllers::system::controller::not_found)
        .method_not_allowed_fallback(crate::controllers::system::controller::method_not_allowed)
        .with_state(pool)
        .layer(crate::middlewares::http::body_limit())
        .layer(crate::middlewares::http::cors(origin))
        .layer(crate::middlewares::http::trace())
}
