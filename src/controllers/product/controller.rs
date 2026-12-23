use crate::{
    errors::api_error::ApiError,
    interfaces::product::{input::ProductInput, query::Search},
    middlewares::{json::ApiJson, query::ApiQuery},
    services::product::service,
    views::product::view::{self, ProductView},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use sqlx::SqlitePool;
pub async fn list(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<Search>,
) -> Result<Json<Value>, ApiError> {
    let (skip, limit) = (query.skip, query.limit.unwrap_or(12));
    let (products, total) = service::list(&pool, query).await?;
    Ok(Json(view::page(products, total, skip, limit)))
}
pub async fn find(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<Json<ProductView>, ApiError> {
    Ok(Json(service::find(&pool, &id).await?.into()))
}
pub async fn create(
    State(pool): State<SqlitePool>,
    ApiJson(input): ApiJson<ProductInput>,
) -> Result<(StatusCode, Json<ProductView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(service::create(&pool, input).await?.into()),
    ))
}
pub async fn replace(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
    ApiJson(input): ApiJson<ProductInput>,
) -> Result<Json<ProductView>, ApiError> {
    Ok(Json(service::replace(&pool, &id, input).await?.into()))
}
pub async fn delete(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    service::delete(&pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
