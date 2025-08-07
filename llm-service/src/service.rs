use async_trait::async_trait;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::context::ConversationContext;
use agentic_core::DepartmentType;

/// Core LLM service trait for all AI operations
#[async_trait]
pub trait LLMService: Send + Sync {
    /// Route user input to the most appropriate department
    async fn route_request(&self, input: &str, context: &ConversationContext) -> Result<DepartmentType>;
    
    /// Enhance department responses with additional context and clarity
    async fn enhance_response(&self, department_response: &str, context: &ConversationContext) -> Result<String>;
    
    /// Analyze user interactions to extract learning opportunities
    async fn analyze_learning_opportunity(&self, interaction: &UserInteraction) -> Result<LearningInsight>;
    
    /// Synthesize knowledge from multiple sources
    async fn synthesize_knowledge(&self, query: &str, sources: &[KnowledgeSource], context: &ConversationContext) -> Result<String>;
    
    /// Check service health and availability
    async fn health_check(&self) -> Result<ServiceHealth>;
}

/// Types of LLM tasks for performance optimization
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LLMTask {
    /// Fast routing decisions
    Routing,
    /// Response enhancement and improvement
    Enhancement,
    /// Knowledge synthesis and analysis
    Synthesis,
    /// Learning pattern analysis
    Analysis,
}

/// User interaction data for learning analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInteraction {
    pub session_id: Uuid,
    pub input: String,
    pub department_routed: DepartmentType,
    pub response: String,
    pub user_satisfaction: Option<i32>, // 1-5 scale
    pub response_time: std::time::Duration,
    pub timestamp: DateTime<Utc>,
}

/// Learning insights extracted from user interactions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningInsight {
    pub insight_type: InsightType,
    pub confidence: f32, // 0.0-1.0
    pub recommendations: Vec<String>,
    pub data_points_needed: Vec<String>,
    pub priority: Priority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InsightType {
    RoutingImprovement,
    ResponseEnhancement,
    DataCollection,
    UserPreference,
    PerformanceOptimization,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

/// Knowledge source for synthesis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeSource {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub summary: String,
    pub source_type: KnowledgeSourceType,
    pub relevance_score: f32, // 0.0-1.0
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KnowledgeSourceType {
    ConversationHistory,
    Documentation,
    ExternalReference,
    UserNote,
    SystemObservation,
}

/// Service health information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceHealth {
    pub is_healthy: bool,
    pub available_models: Vec<ModelInfo>,
    pub response_time_ms: u64,
    pub error_rate: f32, // 0.0-1.0
    pub last_check: DateTime<Utc>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    pub size_gb: f32,
    pub is_loaded: bool,
    pub avg_response_time_ms: u64,
    pub parameters: u64,
}

/// Task context for performance optimization
#[derive(Debug, Clone)]
pub struct TaskContext {
    pub task_type: LLMTask,
    pub urgency: TaskUrgency,
    pub user_patience: UserPatience,
    pub resource_constraints: ResourceConstraints,
}

#[derive(Debug, Clone)]
pub enum TaskUrgency {
    Interactive,  // User waiting for response
    Background,   // Can be delayed
    Batch,        // Process when resources available
}

#[derive(Debug, Clone)]
pub enum UserPatience {
    Low,     // < 1 second expected
    Medium,  // 1-3 seconds acceptable
    High,    // 3-10 seconds acceptable
}

#[derive(Debug, Clone)]
pub struct ResourceConstraints {
    pub max_memory_mb: Option<u64>,
    pub max_cpu_cores: Option<u32>,
    pub max_response_time: std::time::Duration,
}

impl TaskContext {
    pub fn requires_speed(&self) -> bool {
        matches!(self.urgency, TaskUrgency::Interactive) || 
        matches!(self.user_patience, UserPatience::Low)
    }
    
    pub fn new_interactive() -> Self {
        Self {
            task_type: LLMTask::Routing,
            urgency: TaskUrgency::Interactive,
            user_patience: UserPatience::Medium,
            resource_constraints: ResourceConstraints {
                max_memory_mb: Some(512),
                max_cpu_cores: Some(2),
                max_response_time: std::time::Duration::from_secs(2),
            },
        }
    }
    
    pub fn new_background() -> Self {
        Self {
            task_type: LLMTask::Analysis,
            urgency: TaskUrgency::Background,
            user_patience: UserPatience::High,
            resource_constraints: ResourceConstraints {
                max_memory_mb: Some(2048),
                max_cpu_cores: Some(4),
                max_response_time: std::time::Duration::from_secs(30),
            },
        }
    }
}
