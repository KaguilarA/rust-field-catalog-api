use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Request, StatusCode},
};
use field_catalog_api::{app, db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path().join("test.db")).await.unwrap();
    db::migrate(&pool).await.unwrap();
    (
        app(pool, HeaderValue::from_static("http://localhost:8081")),
        dir,
    )
}
async fn request(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.map(|v| v.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
fn input() -> Value {
    json!({"title":"Interview Product", "description":"Example", "priceCents":1299, "category":"demo", "rating":4.5})
}

#[tokio::test]
async fn search_pagination_and_literals() {
    let (app, _dir) = setup().await;
    let (status, page) =
        request(&app, "GET", "/products/search?q=phone&limit=1&skip=1", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 3);
    assert_eq!(page["products"].as_array().unwrap().len(), 1);
    let (_, page) = request(&app, "GET", "/products/search?q=%25", None).await;
    assert_eq!(page["total"], 0);
    assert_eq!(
        request(&app, "GET", "/products?limit=0", None).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        request(&app, "GET", "/products?skip=bad", None).await.0,
        StatusCode::BAD_REQUEST
    );
}
#[tokio::test]
async fn crud_and_cascading_favorites() {
    let (app, _dir) = setup().await;
    let (status, created) = request(&app, "POST", "/products", Some(input())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["price"], 12.99);
    let id = created["id"].as_i64().unwrap();
    for _ in 0..2 {
        assert_eq!(
            request(&app, "PUT", &format!("/favorites/{id}"), None)
                .await
                .0,
            StatusCode::NO_CONTENT
        );
    }
    assert_eq!(
        request(&app, "GET", "/favorites", None).await.1["products"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let mut changed = input();
    changed["priceCents"] = json!(2099);
    assert_eq!(
        request(&app, "PUT", &format!("/products/{id}"), Some(changed))
            .await
            .1["price"],
        20.99
    );
    assert_eq!(
        request(&app, "DELETE", &format!("/products/{id}"), None)
            .await
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        request(&app, "GET", &format!("/products/{id}"), None)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/favorites", None).await.1["products"],
        json!([])
    );
}
#[tokio::test]
async fn validation_and_error_envelope() {
    let (app, _dir) = setup().await;
    for field in ["priceCents", "rating"] {
        let mut invalid = input();
        invalid[field] = json!(-1);
        let (status, error) = request(&app, "POST", "/products", Some(invalid)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(error["error"]["code"].is_string());
    }
    assert_eq!(
        request(&app, "PUT", "/favorites/99999", None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/missing", None).await.1["error"]["code"],
        "not_found"
    );
}
#[tokio::test]
async fn persisted_after_reopening_database_and_migrations_are_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("persist.db");
    let pool = db::open(&path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let app1 = app(
        pool.clone(),
        HeaderValue::from_static("http://localhost:8081"),
    );
    let (_, created) = request(&app1, "POST", "/products", Some(input())).await;
    drop(app1);
    pool.close().await;
    let pool = db::open(path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let app2 = app(pool, HeaderValue::from_static("http://localhost:8081"));
    assert_eq!(
        request(&app2, "GET", &format!("/products/{}", created["id"]), None)
            .await
            .1["title"],
        "Interview Product"
    );
}
