use anyhow::Result;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use agentic_orchestrator::AgenticOrchestrator;
use agentic_api_server::run_server;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentic_api_server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // TODO: Initialize orchestrator with proper configuration
    // For now, create a mock orchestrator
    use agentic_orchestrator::BootstrapManager;
    
    let bootstrap = BootstrapManager::new().await?;
    let orchestrator = Arc::new(
        AgenticOrchestrator::from_bootstrap(bootstrap).await?
    );

    // Get port from environment or use default
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    // Run the server
    run_server(orchestrator, port).await?;

    Ok(())
}
