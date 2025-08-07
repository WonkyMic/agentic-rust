use axum::{
    response::Json,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;
use agentic_orchestrator::AgenticOrchestrator;

pub mod handlers;
pub mod middleware;
pub mod models;

use handlers::*;
use models::*;

/// Main API server state
#[derive(Clone)]
pub struct ApiState {
    pub orchestrator: Arc<AgenticOrchestrator>,
}

/// Create the main router with all routes
pub fn create_router() -> Router<ApiState> {
    Router::new()
        // Health and status endpoints
        .route("/health", get(health_check))
        .route("/api/status", get(get_status))
        .route("/api/metrics", get(get_metrics))
        
        // Organization management
        .route("/api/organization/init", post(init_organization))
        .route("/api/organization/status", get(organization_status))
        
        // Chat and interaction
        .route("/api/chat", post(chat_handler))
        .route("/api/chat/interactive", post(interactive_chat))
        
        // Financial FIRE endpoints
        .route("/api/fire/status", get(fire_status))
        .route("/api/fire/calculate", post(calculate_fire))
        .route("/api/fire/projections", get(fire_projections))
        
        // Department management
        .route("/api/departments", get(list_departments))
        .route("/api/departments/{dept}/status", get(department_status))
        .route("/api/departments/{dept}/query", post(department_query))
        
        // Reports
        .route("/api/reports/overview", get(overview_report))
        .route("/api/reports/fire", get(fire_report))
        .route("/api/reports/departments", get(departments_report))
        
        // Archive and history
        .route("/api/archive/conversations", get(list_conversations))
        .route("/api/archive/conversations/{id}", get(get_conversation))
        
        // Add CORS middleware
        .layer(CorsLayer::permissive())
}

/// Health check endpoint
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        timestamp: chrono::Utc::now(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Run the API server
pub async fn run_server(orchestrator: Arc<AgenticOrchestrator>, port: u16) -> anyhow::Result<()> {
    let state = ApiState { orchestrator };
    
    let app = create_router().with_state(state);
    
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    
    info!("🚀 Agentic API Server starting on port {}", port);
    info!("📊 Health check: http://localhost:{}/health", port);
    info!("💬 Chat API: http://localhost:{}/api/chat", port);
    info!("🔥 FIRE API: http://localhost:{}/api/fire/status", port);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
