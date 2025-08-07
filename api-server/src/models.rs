use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use agentic_core::DepartmentType;

/// API Response Models

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: Utc::now(),
        }
    }
    
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
            timestamp: Utc::now(),
        }
    }
}

/// Chat API Models

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub session_id: Option<Uuid>,
    pub user_preferences: Option<UserPreferences>,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub response: String,
    pub department: DepartmentType,
    pub session_id: Uuid,
    pub learning_insights: Vec<String>,
    pub fire_context: Option<FireContext>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UserPreferences {
    pub learning_style: String,
    pub financial_focus: Vec<String>,
    pub communication_tone: String,
}

/// FIRE API Models

#[derive(Debug, Serialize)]
pub struct FireStatusResponse {
    pub current_net_worth: f64,
    pub fire_number: f64,
    pub progress_percentage: f64,
    pub monthly_savings_needed: f64,
    pub years_to_fire: f64,
    pub milestone_progress: MilestoneProgress,
}

#[derive(Debug, Serialize)]
pub struct MilestoneProgress {
    pub lean_fire: ProgressMilestone,
    pub fire: ProgressMilestone,
    pub fat_fire: ProgressMilestone,
}

#[derive(Debug, Serialize)]
pub struct ProgressMilestone {
    pub target: f64,
    pub progress: f64,
    pub achieved: bool,
}

#[derive(Debug, Deserialize)]
pub struct FireCalculationRequest {
    pub annual_expenses: f64,
    pub current_savings: f64,
    pub monthly_savings: f64,
    pub expected_return: f64,
}

#[derive(Debug, Serialize)]
pub struct FireContext {
    pub progress: f64,
    pub next_milestone: String,
    pub recommendations: Vec<String>,
}

/// Department API Models

#[derive(Debug, Serialize)]
pub struct DepartmentInfo {
    pub department: DepartmentType,
    pub status: String,
    pub capabilities: Vec<String>,
    pub last_activity: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct DepartmentQuery {
    pub query: String,
    pub context: Option<serde_json::Value>,
}

/// Organization API Models

#[derive(Debug, Serialize)]
pub struct OrganizationStatus {
    pub initialized: bool,
    pub departments_active: u32,
    pub total_conversations: u64,
    pub fire_progress: f64,
    pub last_activity: Option<DateTime<Utc>>,
}

/// Archive API Models

#[derive(Debug, Serialize)]
pub struct ConversationSummary {
    pub id: Uuid,
    pub title: String,
    pub department: DepartmentType,
    pub created_at: DateTime<Utc>,
    pub message_count: u32,
}

#[derive(Debug, Serialize)]
pub struct ConversationDetail {
    pub id: Uuid,
    pub title: String,
    pub department: DepartmentType,
    pub created_at: DateTime<Utc>,
    pub messages: Vec<ConversationMessage>,
}

#[derive(Debug, Serialize)]
pub struct ConversationMessage {
    pub role: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}
