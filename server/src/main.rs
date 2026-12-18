use std::net::SocketAddr;

use tracing_subscriber::EnvFilter;
use trainlookup_server::{api, collector, config::Config, db, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config = Config::from_env();
    tracing::info!(?config, "starting");
    let pool = db::connect(&config.database_url).await?;
    let bind = config.bind_addr.clone();
    let trust = config.trust_forwarded_for;
    let state = AppState::new(pool, config).await;

    tokio::spawn(collector::run(state.clone()));

    let app = api::protect(api::router(state), trust);
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(addr = %bind, "listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
