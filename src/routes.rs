use crate::{
    domain::{Product, ProductInput, Search, product_id},
    error::{ApiError, ApiJson, ApiQuery},
    repository,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde_json::{Value, json};
use sqlx::SqlitePool;

pub fn router() -> Router<SqlitePool> {
    Router::new()
        .route("/products", get(list).post(create))
        .route("/products/search", get(list))
        .route("/products/{id}", get(find).put(replace).delete(delete))
        .route("/favorites", get(favorites))
        .route(
            "/favorites/{id}",
            axum::routing::put(save_favorite).delete(remove_favorite),
        )
}
async fn list(
    State(pool): State<SqlitePool>,
    ApiQuery(query): ApiQuery<Search>,
) -> Result<Json<Value>, ApiError> {
    let query = query.validate()?;
    let (products, total) = repository::search(&pool, &query).await?;
    Ok(Json(
        json!({"products":products, "total":total, "skip":query.skip, "limit":query.limit.unwrap_or(12)}),
    ))
}
async fn find(
    State(pool): State<SqlitePool>,
    Path(raw): Path<String>,
) -> Result<Json<Product>, ApiError> {
    Ok(Json(repository::find(&pool, product_id(&raw)?).await?))
}
async fn create(
    State(pool): State<SqlitePool>,
    ApiJson(input): ApiJson<ProductInput>,
) -> Result<(StatusCode, Json<Product>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(repository::create(&pool, input.validate()?).await?),
    ))
}
async fn replace(
    State(pool): State<SqlitePool>,
    Path(raw): Path<String>,
    ApiJson(input): ApiJson<ProductInput>,
) -> Result<Json<Product>, ApiError> {
    Ok(Json(
        repository::replace(&pool, product_id(&raw)?, input.validate()?).await?,
    ))
}
async fn delete(
    State(pool): State<SqlitePool>,
    Path(raw): Path<String>,
) -> Result<StatusCode, ApiError> {
    repository::delete(&pool, product_id(&raw)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn favorites(State(pool): State<SqlitePool>) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"products":repository::favorites(&pool).await?}),
    ))
}
async fn save_favorite(
    State(pool): State<SqlitePool>,
    Path(raw): Path<String>,
) -> Result<StatusCode, ApiError> {
    repository::save_favorite(&pool, product_id(&raw)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn remove_favorite(
    State(pool): State<SqlitePool>,
    Path(raw): Path<String>,
) -> Result<StatusCode, ApiError> {
    repository::remove_favorite(&pool, product_id(&raw)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
