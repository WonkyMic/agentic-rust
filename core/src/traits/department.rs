use async_trait::async_trait;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;

use super::super::{
    DepartmentType, OperatingMode, TransitionReadiness,
    messaging::DepartmentMessage,  // Use the messaging version
};

#[async_trait]
pub trait Department: Send + Sync {
    fn department_type(&self) -> DepartmentType;
    fn current_mode(&self) -> &OperatingMode;
    async fn transition_readiness(&self) -> TransitionReadiness;
    async fn process_message(&mut self, message: DepartmentMessage) -> Result<Option<DepartmentMessage>>;
    async fn generate_periodic_report(&self) -> DepartmentReport;
    async fn startup(&mut self) -> Result<()>;
    async fn shutdown(&mut self) -> Result<()>;
    
    // Learning mode specific methods
    async fn record_observation(&mut self, observation: Observation) -> Result<()>;
    async fn evaluate_transition(&mut self) -> Result<bool>;
    
    // Action mode specific methods
    async fn execute_action(&mut self, action: DepartmentAction) -> Result<ActionResult>;
    async fn update_performance_metrics(&mut self, result: &ActionResult) -> Result<()>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentReport {
    pub department: DepartmentType,
    pub report_id: Uuid,
    pub generated_at: DateTime<Utc>,
    pub operating_mode: OperatingMode,
    pub performance_metrics: PerformanceMetrics,
    pub key_activities: Vec<String>,
    pub recommendations: Vec<String>,
    pub escalations: Vec<Escalation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub messages_processed: u64,
    pub successful_actions: u32,
    pub failed_actions: u32,
    pub average_response_time_ms: f64,
    pub confidence_score: f32,
    pub value_alignment_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: Uuid,
    pub department: DepartmentType,
    pub observation_type: ObservationType,
    pub content: String,
    pub context: serde_json::Value,
    pub confidence: f32,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObservationType {
    UserInteraction,
    DecisionPattern,
    SuccessfulOutcome,
    FailedOutcome,
    ExternalDataPoint,
    CrossDepartmentInsight,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentAction {
    pub id: Uuid,
    pub action_type: ActionType,
    pub description: String,
    pub parameters: serde_json::Value,
    pub expected_outcome: String,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    Analysis,
    Recommendation,
    DataCollection,
    ProcessExecution,
    CommunityEngagement,
    FinancialCalculation,
    DocumentGeneration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,    // Safe to execute autonomously
    Medium, // Requires validation
    High,   // Requires explicit approval
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub action_id: Uuid,
    pub success: bool,
    pub outcome: String,
    pub metrics: HashMap<String, f64>,
    pub artifacts_generated: Vec<String>,
    pub next_actions: Vec<DepartmentAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Escalation {
    pub id: Uuid,
    pub escalation_type: EscalationType,
    pub description: String,
    pub severity: EscalationSeverity,
    pub requires_immediate_attention: bool,
    pub suggested_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EscalationType {
    FinancialImpact,
    CommunityImpact,
    TechnicalIssue,
    ResourceConstraint,
    MissionAlignment,
    PerformanceIssue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EscalationSeverity {
    Info,
    Warning,
    Critical,
    Emergency,
}
