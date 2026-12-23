use crate::{
    errors::api_error::ApiError,
    interfaces::product::{input::ProductInput, query::Search},
    models::product::model::Product,
    repositories::product::repository,
    services::product::validation::product_id,
};
use sqlx::SqlitePool;
pub async fn list(pool: &SqlitePool, query: Search) -> Result<(Vec<Product>, i64), ApiError> {
    repository::search(pool, &query.validate()?).await
}
pub async fn find(pool: &SqlitePool, id: &str) -> Result<Product, ApiError> {
    repository::find(pool, product_id(id)?).await
}
pub async fn create(pool: &SqlitePool, input: ProductInput) -> Result<Product, ApiError> {
    repository::create(pool, input.validate()?).await
}
pub async fn replace(
    pool: &SqlitePool,
    id: &str,
    input: ProductInput,
) -> Result<Product, ApiError> {
    repository::replace(pool, product_id(id)?, input.validate()?).await
}
pub async fn delete(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    repository::delete(pool, product_id(id)?).await
}
