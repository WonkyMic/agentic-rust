use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;
use uuid::Uuid;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use super::super::DepartmentType;

pub type SharedHierarchicalState = Arc<RwLock<HierarchicalState>>;

#[derive(Debug)]
pub struct HierarchicalState {
    pub global: GlobalState,
    pub departments: HashMap<DepartmentType, DepartmentState>,
    pub sessions: HashMap<Uuid, SessionState>,
}

impl HierarchicalState {
    pub fn new() -> Self {
        Self {
            global: GlobalState::new(),
            departments: HashMap::new(),
            sessions: HashMap::new(),
        }
    }

    pub fn create_shared() -> SharedHierarchicalState {
        Arc::new(RwLock::new(Self::new()))
    }

    pub async fn create_session(&mut self, session_id: Uuid) -> Result<()> {
        let session = SessionState::new(session_id);
        self.sessions.insert(session_id, session);
        Ok(())
    }

    pub async fn get_department_state(&self, dept_type: &DepartmentType) -> Option<&DepartmentState> {
        self.departments.get(dept_type)
    }

    pub async fn get_department_state_mut(&mut self, dept_type: &DepartmentType) -> Option<&mut DepartmentState> {
        self.departments.get_mut(dept_type)
    }

    pub async fn initialize_department(&mut self, dept_type: DepartmentType) -> Result<()> {
        let dept_state = DepartmentState::new(dept_type.clone());
        self.departments.insert(dept_type, dept_state);
        Ok(())
    }

    pub async fn get_session(&self, session_id: &Uuid) -> Option<&SessionState> {
        self.sessions.get(session_id)
    }

    pub async fn get_session_mut(&mut self, session_id: &Uuid) -> Option<&mut SessionState> {
        self.sessions.get_mut(session_id)
    }
}

#[derive(Debug)]
pub struct GlobalState {
    pub knowledge_base: KnowledgeBase,
    pub agent_registry: AgentRegistry,
    pub system_configuration: SystemConfiguration,
    pub audit_trail: Vec<AuditEntry>,
}

impl GlobalState {
    pub fn new() -> Self {
        Self {
            knowledge_base: KnowledgeBase::new(),
            agent_registry: AgentRegistry::new(),
            system_configuration: SystemConfiguration::default(),
            audit_trail: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct DepartmentState {
    pub department_type: DepartmentType,
    pub working_memory: HashMap<String, serde_json::Value>,
    pub active_agents: Vec<Uuid>,
    pub pending_actions: Vec<super::super::DepartmentAction>,
    pub performance_history: Vec<PerformanceSnapshot>,
    pub learning_data: LearningData,
}

impl DepartmentState {
    pub fn new(department_type: DepartmentType) -> Self {
        Self {
            department_type,
            working_memory: HashMap::new(),
            active_agents: Vec::new(),
            pending_actions: Vec::new(),
            performance_history: Vec::new(),
            learning_data: LearningData::new(),
        }
    }

    pub async fn store_working_data(&mut self, key: String, value: serde_json::Value) -> Result<()> {
        self.working_memory.insert(key, value);
        Ok(())
    }

    pub async fn get_working_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.working_memory.get(key)
    }

    pub async fn add_learning_observation(&mut self, observation: super::super::Observation) -> Result<()> {
        self.learning_data.observations.push(observation);
        self.learning_data.update_confidence();
        Ok(())
    }
}

#[derive(Debug)]
pub struct SessionState {
    pub session_id: Uuid,
    pub context: serde_json::Value,
    pub intermediate_results: HashMap<String, serde_json::Value>,
    pub active_workflows: Vec<WorkflowState>,
    pub session_metrics: SessionMetrics,
}

impl SessionState {
    pub fn new(session_id: Uuid) -> Self {
        Self {
            session_id,
            context: serde_json::Value::Null,
            intermediate_results: HashMap::new(),
            active_workflows: Vec::new(),
            session_metrics: SessionMetrics::default(),
        }
    }
}

#[derive(Debug)]
pub struct KnowledgeBase {
    pub entities: HashMap<String, EntityData>,
    pub relationships: Vec<RelationshipData>,
    pub documents: HashMap<Uuid, DocumentData>,
    pub tags: HashMap<String, Vec<Uuid>>,
}

impl KnowledgeBase {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            relationships: Vec::new(),
            documents: HashMap::new(),
            tags: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct AgentRegistry {
    pub registered_agents: HashMap<Uuid, AgentInfo>,
    pub capability_index: HashMap<String, Vec<Uuid>>,
    pub performance_ratings: HashMap<Uuid, f32>,
}

impl AgentRegistry {
    pub fn new() -> Self {
        Self {
            registered_agents: HashMap::new(),
            capability_index: HashMap::new(),
            performance_ratings: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemConfiguration {
    pub learning_thresholds: LearningThresholds,
    pub decision_weights: DecisionWeights,
    pub performance_targets: PerformanceTargets,
}

impl Default for SystemConfiguration {
    fn default() -> Self {
        Self {
            learning_thresholds: LearningThresholds::default(),
            decision_weights: DecisionWeights::default(),
            performance_targets: PerformanceTargets::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LearningThresholds {
    pub min_observations: usize,
    pub confidence_threshold: f32,
    pub validation_threshold: u32,
    pub time_threshold_days: u32,
}

impl Default for LearningThresholds {
    fn default() -> Self {
        Self {
            min_observations: 10,
            confidence_threshold: 0.7,
            validation_threshold: 5,
            time_threshold_days: 14,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DecisionWeights {
    pub importance_weight: f32,
    pub urgency_weight: f32,
    pub alignment_weight: f32,
    pub financial_weight: f32,
    pub community_weight: f32,
}

impl Default for DecisionWeights {
    fn default() -> Self {
        Self {
            importance_weight: 0.4,
            urgency_weight: 0.3,
            alignment_weight: 0.15,
            financial_weight: 0.1,
            community_weight: 0.05,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PerformanceTargets {
    pub response_time_ms: u64,
    pub success_rate: f32,
    pub uptime_percentage: f32,
}

impl Default for PerformanceTargets {
    fn default() -> Self {
        Self {
            response_time_ms: 5000, // 5 seconds
            success_rate: 0.85,     // 85% success rate
            uptime_percentage: 0.99, // 99% uptime
        }
    }
}

// Supporting types
#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceSnapshot {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metrics: HashMap<String, f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LearningData {
    pub observations: Vec<super::super::Observation>,
    pub patterns: Vec<Pattern>,
    pub confidence_score: f32,
}

impl LearningData {
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
            patterns: Vec::new(),
            confidence_score: 0.0,
        }
    }

    pub fn update_confidence(&mut self) {
        // Simple confidence calculation based on observations
        let observation_count = self.observations.len() as f32;
        self.confidence_score = (observation_count / 20.0).min(1.0); // Max confidence at 20 observations
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Pattern {
    pub pattern_id: Uuid,
    pub description: String,
    pub confidence: f32,
    pub supporting_observations: Vec<Uuid>,
}

#[derive(Debug)]
pub struct WorkflowState {
    pub workflow_id: Uuid,
    pub status: WorkflowStatus,
    pub current_step: usize,
    pub context: serde_json::Value,
}

#[derive(Debug)]
pub enum WorkflowStatus {
    Running,
    Paused,
    Completed,
    Failed { reason: String },
}

#[derive(Debug, Default)]
pub struct SessionMetrics {
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    pub actions_completed: u32,
    pub errors_encountered: u32,
}

#[derive(Debug)]
pub struct AuditEntry {
    pub entry_id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub event_type: AuditEventType,
    pub department: Option<DepartmentType>,
    pub description: String,
    pub metadata: serde_json::Value,
}

#[derive(Debug)]
pub enum AuditEventType {
    StateChange,
    Decision,
    Action,
    Error,
    Configuration,
}

#[derive(Debug)]
pub struct EntityData {
    pub entity_id: Uuid,
    pub entity_type: String,
    pub properties: HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct RelationshipData {
    pub from_entity: Uuid,
    pub to_entity: Uuid,
    pub relationship_type: String,
    pub properties: HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct DocumentData {
    pub document_id: Uuid,
    pub title: String,
    pub content: String,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct AgentInfo {
    pub agent_id: Uuid,
    pub agent_type: super::super::AgentType,
    pub capabilities: Vec<super::super::Capability>,
    pub health_status: super::super::HealthStatus,
}
