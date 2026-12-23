use crate::{errors::api_error::ApiError, services::favorite::service, views::favorite::view};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use sqlx::SqlitePool;
pub async fn list(State(pool): State<SqlitePool>) -> Result<Json<Value>, ApiError> {
    Ok(Json(view::list(service::list(&pool).await?)))
}
pub async fn save(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    service::save(&pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn remove(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    service::remove(&pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
