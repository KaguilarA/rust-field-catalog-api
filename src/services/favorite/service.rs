use crate::{
    errors::api_error::ApiError, models::product::model::Product,
    repositories::favorite::repository, services::product::validation::product_id,
};
use sqlx::SqlitePool;
pub async fn list(pool: &SqlitePool) -> Result<Vec<Product>, ApiError> {
    repository::favorites(pool).await
}
pub async fn save(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    repository::save_favorite(pool, product_id(id)?).await
}
pub async fn remove(pool: &SqlitePool, id: &str) -> Result<(), ApiError> {
    repository::remove_favorite(pool, product_id(id)?).await
}
