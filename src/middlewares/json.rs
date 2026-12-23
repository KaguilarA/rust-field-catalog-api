use crate::errors::api_error::ApiError;
use axum::extract::{FromRequest, Json, Request};
use serde::de::DeserializeOwned;
pub struct ApiJson<T>(pub T);
impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        Json::<T>::from_request(req, state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|rejection| ApiError {
                status: rejection.status(),
                code: "invalid_json",
                message: rejection.body_text(),
            })
    }
}
