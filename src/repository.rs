use crate::{
    domain::{Product, ProductInput, Search},
    error::ApiError,
};
use sqlx::SqlitePool;

pub async fn search(pool: &SqlitePool, query: &Search) -> Result<(Vec<Product>, i64), ApiError> {
    let category = query.category.as_ref().map(|c| c.trim().to_lowercase());
    // instr treats %, _ and quotes as literal search characters, not LIKE patterns.
    // A read transaction gives count + page a consistent snapshot during concurrent writes.
    let mut tx = pool.begin().await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM products WHERE instr(lower(title), lower(?1)) > 0 AND (?2 IS NULL OR category = ?2)")
        .bind(query.q.trim())
        .bind(&category)
        .fetch_one(&mut *tx)
        .await?;
    let products =
        sqlx::query_as::<_, Product>("SELECT id, title, description, price_cents, category, thumbnail, rating, price_cents / 100.0 AS price FROM products WHERE instr(lower(title), lower(?1)) > 0 AND (?2 IS NULL OR category = ?2) ORDER BY id LIMIT ?3 OFFSET ?4")
            .bind(query.q.trim())
            .bind(&category)
            .bind(query.limit.unwrap_or(12))
            .bind(query.skip)
            .fetch_all(&mut *tx)
            .await?;
    tx.commit().await?;
    Ok((products, total))
}
pub async fn find(pool: &SqlitePool, id: i64) -> Result<Product, ApiError> {
    Ok(sqlx::query_as("SELECT id, title, description, price_cents, category, thumbnail, rating, price_cents / 100.0 AS price FROM products WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await?)
}
pub async fn create(pool: &SqlitePool, input: ProductInput) -> Result<Product, ApiError> {
    let result = sqlx::query("INSERT INTO products(title, description, price_cents, category, thumbnail, rating) VALUES(?, ?, ?, ?, ?, ?)")
        .bind(input.title).bind(input.description).bind(input.price_cents).bind(input.category).bind(input.thumbnail).bind(input.rating).execute(pool).await?;
    find(pool, result.last_insert_rowid()).await
}
pub async fn replace(pool: &SqlitePool, id: i64, input: ProductInput) -> Result<Product, ApiError> {
    let result = sqlx::query("UPDATE products SET title=?, description=?, price_cents=?, category=?, thumbnail=?, rating=? WHERE id=?")
        .bind(input.title).bind(input.description).bind(input.price_cents).bind(input.category).bind(input.thumbnail).bind(input.rating).bind(id).execute(pool).await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    find(pool, id).await
}
pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), ApiError> {
    if sqlx::query("DELETE FROM products WHERE id=?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected()
        == 0
    {
        return Err(ApiError::not_found());
    }
    Ok(())
}
pub async fn favorites(pool: &SqlitePool) -> Result<Vec<Product>, ApiError> {
    Ok(sqlx::query_as("SELECT id, title, description, price_cents, category, thumbnail, rating, price_cents / 100.0 AS price FROM products WHERE id IN (SELECT product_id FROM favorites) ORDER BY id")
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
