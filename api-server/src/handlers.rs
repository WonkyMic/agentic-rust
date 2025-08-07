use axum::{
    extract::{Path, State},
    response::Json,
    http::StatusCode,
};
use tracing::info;
use uuid::Uuid;

use crate::{ApiState, models::*};
use agentic_core::DepartmentType;

/// Get organization status
pub async fn get_status(State(_state): State<ApiState>) -> Result<Json<ApiResponse<OrganizationStatus>>, StatusCode> {
    info!("Getting organization status");
    
    // TODO: Implement actual status checking
    let status = OrganizationStatus {
        initialized: true,
        departments_active: 4,
        total_conversations: 42,
        fire_progress: 22.7,
        last_activity: Some(chrono::Utc::now()),
    };
    
    Ok(Json(ApiResponse::success(status)))
}

/// Get system metrics
pub async fn get_metrics(State(_state): State<ApiState>) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    info!("Getting system metrics");
    
    // TODO: Implement actual metrics collection
    let metrics = serde_json::json!({
        "requests_total": 1234,
        "response_time_avg": 250,
        "errors_rate": 0.02,
        "cache_hit_rate": 0.85,
        "departments": {
            "statistics": { "requests": 400, "avg_time": 180 },
            "research": { "requests": 300, "avg_time": 320 },
            "marketing": { "requests": 250, "avg_time": 290 },
            "archive": { "requests": 284, "avg_time": 120 }
        }
    });
    
    Ok(Json(ApiResponse::success(metrics)))
}

/// Initialize organization
pub async fn init_organization(State(_state): State<ApiState>) -> Result<Json<ApiResponse<String>>, StatusCode> {
    info!("Initializing organization");
    
    // TODO: Call orchestrator initialization - requires mutable access
    // For now, return success as a mock implementation
    Ok(Json(ApiResponse::success("Organization initialized successfully (mock)".to_string())))
}

/// Get organization status
pub async fn organization_status(State(_state): State<ApiState>) -> Result<Json<ApiResponse<OrganizationStatus>>, StatusCode> {
    get_status(State(_state)).await
}

/// Main chat handler
pub async fn chat_handler(
    State(_state): State<ApiState>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ApiResponse<ChatResponse>>, StatusCode> {
    info!("Processing chat request: {}", request.message);
    
    let session_id = request.session_id.unwrap_or_else(|| Uuid::new_v4());
    
    // TODO: Route through orchestrator
    // For now, return a mock response
    let response = ChatResponse {
        response: format!("Processing your request: '{}'. This is a demo response from the API server.", request.message),
        department: DepartmentType::Statistics,
        session_id,
        learning_insights: vec![
            "Consider tracking this expense category".to_string(),
            "This aligns with your FIRE goals".to_string(),
        ],
        fire_context: Some(FireContext {
            progress: 22.7,
            next_milestone: "Lean FIRE ($625k)".to_string(),
            recommendations: vec![
                "Increase monthly savings by $200".to_string(),
                "Review investment allocation".to_string(),
            ],
        }),
    };
    
    Ok(Json(ApiResponse::success(response)))
}

/// Interactive chat with streaming
pub async fn interactive_chat(
    State(_state): State<ApiState>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ApiResponse<ChatResponse>>, StatusCode> {
    // For now, same as regular chat
    chat_handler(State(_state), Json(request)).await
}

/// Get FIRE status
pub async fn fire_status(State(_state): State<ApiState>) -> Result<Json<ApiResponse<FireStatusResponse>>, StatusCode> {
    info!("Getting FIRE status");
    
    let status = FireStatusResponse {
        current_net_worth: 50000.0,
        fire_number: 1250000.0,
        progress_percentage: 4.0,
        monthly_savings_needed: 4167.0,
        years_to_fire: 18.5,
        milestone_progress: MilestoneProgress {
            lean_fire: ProgressMilestone {
                target: 625000.0,
                progress: 8.0,
                achieved: false,
            },
            fire: ProgressMilestone {
                target: 1250000.0,
                progress: 4.0,
                achieved: false,
            },
            fat_fire: ProgressMilestone {
                target: 2500000.0,
                progress: 2.0,
                achieved: false,
            },
        },
    };
    
    Ok(Json(ApiResponse::success(status)))
}

/// Calculate FIRE projections
pub async fn calculate_fire(
    State(_state): State<ApiState>,
    Json(request): Json<FireCalculationRequest>,
) -> Result<Json<ApiResponse<FireStatusResponse>>, StatusCode> {
    info!("Calculating FIRE projections");
    
    // Simple FIRE calculation using 25x rule
    let fire_number = request.annual_expenses * 25.0;
    let progress = request.current_savings / fire_number * 100.0;
    let remaining = fire_number - request.current_savings;
    let years_to_fire = if request.monthly_savings > 0.0 {
        remaining / (request.monthly_savings * 12.0)
    } else {
        f64::INFINITY
    };
    
    let status = FireStatusResponse {
        current_net_worth: request.current_savings,
        fire_number,
        progress_percentage: progress,
        monthly_savings_needed: remaining / (20.0 * 12.0), // 20 years assumption
        years_to_fire,
        milestone_progress: MilestoneProgress {
            lean_fire: ProgressMilestone {
                target: fire_number * 0.5,
                progress: (request.current_savings / (fire_number * 0.5)) * 100.0,
                achieved: request.current_savings >= fire_number * 0.5,
            },
            fire: ProgressMilestone {
                target: fire_number,
                progress,
                achieved: request.current_savings >= fire_number,
            },
            fat_fire: ProgressMilestone {
                target: fire_number * 2.0,
                progress: (request.current_savings / (fire_number * 2.0)) * 100.0,
                achieved: request.current_savings >= fire_number * 2.0,
            },
        },
    };
    
    Ok(Json(ApiResponse::success(status)))
}

/// Get FIRE projections over time
pub async fn fire_projections(State(_state): State<ApiState>) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    info!("Getting FIRE projections");
    
    // TODO: Generate actual projections
    let projections = serde_json::json!({
        "projections": [
            { "year": 2024, "net_worth": 50000, "fire_progress": 4.0 },
            { "year": 2025, "net_worth": 75000, "fire_progress": 6.0 },
            { "year": 2030, "net_worth": 300000, "fire_progress": 24.0 },
            { "year": 2035, "net_worth": 800000, "fire_progress": 64.0 },
            { "year": 2040, "net_worth": 1250000, "fire_progress": 100.0 }
        ]
    });
    
    Ok(Json(ApiResponse::success(projections)))
}

/// List all departments
pub async fn list_departments(State(_state): State<ApiState>) -> Result<Json<ApiResponse<Vec<DepartmentInfo>>>, StatusCode> {
    info!("Listing departments");
    
    let departments = vec![
        DepartmentInfo {
            department: DepartmentType::Statistics,
            status: "active".to_string(),
            capabilities: vec!["Data analysis".to_string(), "Financial metrics".to_string()],
            last_activity: Some(chrono::Utc::now()),
        },
        DepartmentInfo {
            department: DepartmentType::Research,
            status: "active".to_string(),
            capabilities: vec!["Market research".to_string(), "Investment analysis".to_string()],
            last_activity: Some(chrono::Utc::now()),
        },
        DepartmentInfo {
            department: DepartmentType::Archive,
            status: "active".to_string(),
            capabilities: vec!["Conversation history".to_string(), "Knowledge management".to_string()],
            last_activity: Some(chrono::Utc::now()),
        },
    ];
    
    Ok(Json(ApiResponse::success(departments)))
}

/// Get department status
pub async fn department_status(
    State(_state): State<ApiState>,
    Path(dept): Path<String>,
) -> Result<Json<ApiResponse<DepartmentInfo>>, StatusCode> {
    info!("Getting status for department: {}", dept);
    
    // TODO: Parse department type and get actual status
    let department_info = DepartmentInfo {
        department: DepartmentType::Statistics, // TODO: Parse from dept string
        status: "active".to_string(),
        capabilities: vec!["Demo capability".to_string()],
        last_activity: Some(chrono::Utc::now()),
    };
    
    Ok(Json(ApiResponse::success(department_info)))
}

/// Query specific department
pub async fn department_query(
    State(_state): State<ApiState>,
    Path(dept): Path<String>,
    Json(query): Json<DepartmentQuery>,
) -> Result<Json<ApiResponse<String>>, StatusCode> {
    info!("Querying department {} with: {}", dept, query.query);
    
    // TODO: Route to specific department
    let response = format!("Department {} processed query: {}", dept, query.query);
    
    Ok(Json(ApiResponse::success(response)))
}

/// Generate overview report
pub async fn overview_report(State(_state): State<ApiState>) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    info!("Generating overview report");
    
    let report = serde_json::json!({
        "summary": {
            "fire_progress": 22.7,
            "monthly_savings": 2500.0,
            "net_worth": 50000.0,
            "departments_active": 4
        },
        "recent_activity": [
            { "type": "savings", "amount": 2500, "date": "2024-08-01" },
            { "type": "investment", "amount": 1000, "date": "2024-07-15" }
        ],
        "recommendations": [
            "Increase emergency fund to 6 months",
            "Review investment allocation",
            "Set up automatic savings increase"
        ]
    });
    
    Ok(Json(ApiResponse::success(report)))
}

/// Generate FIRE report
pub async fn fire_report(State(_state): State<ApiState>) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    info!("Generating FIRE report");
    
    let report = serde_json::json!({
        "current_status": {
            "net_worth": 50000,
            "fire_number": 1250000,
            "progress": 4.0,
            "years_remaining": 18.5
        },
        "milestones": {
            "lean_fire": { "target": 625000, "progress": 8.0 },
            "fire": { "target": 1250000, "progress": 4.0 },
            "fat_fire": { "target": 2500000, "progress": 2.0 }
        },
        "recommendations": [
            "Optimize investment allocation for growth",
            "Consider tax-advantaged accounts",
            "Track expenses more carefully"
        ]
    });
    
    Ok(Json(ApiResponse::success(report)))
}

/// Generate departments report
pub async fn departments_report(State(_state): State<ApiState>) -> Result<Json<ApiResponse<serde_json::Value>>, StatusCode> {
    info!("Generating departments report");
    
    let report = serde_json::json!({
        "departments": [
            {
                "name": "Statistics",
                "requests": 156,
                "avg_response_time": 180,
                "success_rate": 98.5
            },
            {
                "name": "Research", 
                "requests": 89,
                "avg_response_time": 320,
                "success_rate": 96.2
            }
        ],
        "total_requests": 245,
        "overall_success_rate": 97.6
    });
    
    Ok(Json(ApiResponse::success(report)))
}

/// List conversation archive
pub async fn list_conversations(State(_state): State<ApiState>) -> Result<Json<ApiResponse<Vec<ConversationSummary>>>, StatusCode> {
    info!("Listing conversation archive");
    
    let conversations = vec![
        ConversationSummary {
            id: Uuid::new_v4(),
            title: "FIRE Planning Discussion".to_string(),
            department: DepartmentType::Statistics,
            created_at: chrono::Utc::now(),
            message_count: 12,
        },
        ConversationSummary {
            id: Uuid::new_v4(),
            title: "Investment Analysis".to_string(),
            department: DepartmentType::Research,
            created_at: chrono::Utc::now(),
            message_count: 8,
        },
    ];
    
    Ok(Json(ApiResponse::success(conversations)))
}

/// Get conversation details
pub async fn get_conversation(
    State(_state): State<ApiState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<ConversationDetail>>, StatusCode> {
    info!("Getting conversation details for {}", id);
    
    let conversation = ConversationDetail {
        id,
        title: "Sample Conversation".to_string(),
        department: DepartmentType::Statistics,
        created_at: chrono::Utc::now(),
        messages: vec![
            ConversationMessage {
                role: "user".to_string(),
                content: "What's my FIRE progress?".to_string(),
                timestamp: chrono::Utc::now(),
            },
            ConversationMessage {
                role: "assistant".to_string(),
                content: "Your current FIRE progress is 22.7%...".to_string(),
                timestamp: chrono::Utc::now(),
            },
        ],
    };
    
    Ok(Json(ApiResponse::success(conversation)))
}
