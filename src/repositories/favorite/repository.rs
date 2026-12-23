use crate::{errors::api_error::ApiError, models::product::model::Product};
use sqlx::SqlitePool;

pub async fn favorites(pool: &SqlitePool) -> Result<Vec<Product>, ApiError> {
    Ok(sqlx::query_as("SELECT id, title, description, price_cents, category, thumbnail, rating FROM products WHERE id IN (SELECT product_id FROM favorites) ORDER BY id")
    .fetch_all(pool)
    .await?)
}

pub async fn save_favorite(pool: &SqlitePool, id: i64) -> Result<(), ApiError> {
    // One statement avoids a find-then-insert race against deletion of the product.
    let result = sqlx::query("INSERT INTO favorites(product_id) SELECT id FROM products WHERE id=? ON CONFLICT(product_id) DO UPDATE SET product_id=excluded.product_id")
        .bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(())
}

pub async fn remove_favorite(pool: &SqlitePool, id: i64) -> Result<(), ApiError> {
    sqlx::query("DELETE FROM favorites WHERE product_id=?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
