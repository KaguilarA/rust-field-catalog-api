use crate::{
    app,
    config::{database as db, runtime::Runtime},
};
use std::path::Path;
/// Bootstrap the single HTTP application and shut its pool down gracefully.
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let config = Runtime::from_env()?;
    if let Some(parent) = Path::new(&config.database_path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    let pool = db::open(&config.database_path).await?;
    db::migrate(&pool).await?;
    let listener = tokio::net::TcpListener::bind(config.address).await?;
    tracing::info!(address=%config.address,"API ready");
    axum::serve(listener, app(pool.clone(), config.origin))
        .with_graceful_shutdown(shutdown())
        .await?;
    pool.close().await;
    Ok(())
}

async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = interrupt => {}, _ = terminate => {} }
}
