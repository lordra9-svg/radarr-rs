use std::sync::Arc;

use anyhow::Result;
use radarr_rs::bootstrap;
use radarr_rs::build_app;
use radarr_rs::config::Config;
use radarr_rs::db;
use radarr_rs::metadata::MetadataProvider;
use radarr_rs::metadata::UnconfiguredMetadataProvider;
use radarr_rs::metadata::tmdb::TmdbProvider;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,radarr_rs=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let metadata: Arc<dyn MetadataProvider> = match config.metadata_provider.as_str() {
        "tmdb" => Arc::new(TmdbProvider::new(
            config.tmdb_api_key.clone(),
            &config.tmdb_url,
        )?),
        _ => Arc::new(UnconfiguredMetadataProvider),
    };
    let state = bootstrap::sqlite_state(
        pool,
        metadata,
        config.api_key.clone(),
        config.secure_cookies,
    )
    .await;

    // Ensure the API key exists and is logged before serving requests.
    state.auth.api_key().await?;

    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await?;

    tracing::info!(
        address = %format!("{}:{}", config.host, config.port),
        database = %config.database_url,
        "radarr-rs listening"
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
