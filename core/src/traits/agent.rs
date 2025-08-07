use async_trait::async_trait;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[async_trait]
pub trait Agent: Send + Sync {
    fn agent_id(&self) -> Uuid;
    fn agent_type(&self) -> AgentType;
    fn capabilities(&self) -> Vec<Capability>;
    async fn can_handle(&self, action: &super::super::DepartmentAction) -> f32; // 0.0-1.0 confidence
    async fn execute(&mut self, action: super::super::DepartmentAction) -> Result<super::super::ActionResult>;
    async fn health_check(&self) -> HealthStatus;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentType {
    Planner,
    Analyzer,
    Executor,
    Communicator,
    Validator,
    Researcher,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub name: String,
    pub description: String,
    pub proficiency_level: f32, // 0.0-1.0
    pub resource_requirements: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Degraded { reason: String },
    Unhealthy { reason: String },
    Offline,
}
