//! Git server with HTTP smart protocol support
//!
//! This binary provides:
//! - Git HTTP smart protocol (clone, push, pull)
//! - Leptos SSR web UI
//! - REST API for repository management

use axum::{
    routing::get,
    Router,
};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod git_http;
mod state;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "git_server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting MyGit server...");

    // Build application state
    let state = state::AppState::new().await?;

    // Build router
    let app = Router::new()
        .route("/", get(|| async { "MyGit Server - Coming Soon!" }))
        .route("/health", get(|| async { "OK" }))
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
