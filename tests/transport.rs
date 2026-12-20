use axum::{
    body::Body,
    http::{HeaderValue, Request, StatusCode},
};
use field_catalog_api::{app, db};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn health_openapi_and_cors() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path().join("http.db")).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app(pool, HeaderValue::from_static("http://localhost:8081"));
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let spec: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(spec["openapi"], "3.1.0");
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/products")
                .header("origin", "http://localhost:8081")
                .header("access-control-request-method", "POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://localhost:8081"
    );
}
#[tokio::test]
async fn json_rejection_and_body_limits() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path().join("http.db")).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app(pool, HeaderValue::from_static("http://localhost:8081"));
    for (body, status) in [
        ("{".to_owned(), StatusCode::BAD_REQUEST),
        ("x".repeat(40000), StatusCode::PAYLOAD_TOO_LARGE),
    ] {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/products")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let error: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(error["error"]["code"], "invalid_json");
    }
}
