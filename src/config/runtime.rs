use axum::http::HeaderValue;
use std::{env, net::SocketAddr};
/// Environment configuration parsed once before startup.
pub struct Runtime {
    pub database_path: String,
    pub address: SocketAddr,
    pub origin: HeaderValue,
}
impl Runtime {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            database_path: env::var("DATABASE_PATH").unwrap_or_else(|_| "data/app.db".into()),
            address: env::var("BIND_ADDRESS")
                .unwrap_or_else(|_| "127.0.0.1:3101".into())
                .parse()?,
            origin: env::var("CORS_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:8081".into())
                .parse()?,
        })
    }
}
