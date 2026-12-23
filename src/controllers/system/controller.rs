use crate::errors::api_error::ApiError;
use crate::views::system::view;
use axum::{
    Json,
    http::{StatusCode, header},
};
use serde_json::Value;

pub async fn health() -> Json<Value> {
    Json(view::health())
}

pub async fn openapi() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "application/json")],
        view::openapi(),
    )
}

pub async fn not_found() -> ApiError {
    ApiError::not_found()
}

pub async fn method_not_allowed() -> ApiError {
    ApiError {
        status: StatusCode::METHOD_NOT_ALLOWED,
        code: "method_not_allowed",
        message: "Method not allowed".into(),
    }
}
