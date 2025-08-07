use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalMissionStatement {
    pub core_purpose: String,
    pub strategic_vision: String, 
    pub legacy_commitment: String,
    pub operational_philosophy: String,
    pub core_values: Vec<CoreValue>,
}

impl Default for PersonalMissionStatement {
    fn default() -> Self {
        Self {
            core_purpose: "I transform theoretical concepts into practical applications that solve real-world problems, fostering community collaboration while maintaining unwavering standards of honesty, integrity, reliability, loyalty, and service.".to_string(),
            strategic_vision: "I leverage my expertise in distributed systems and emerging agentic technologies to create documented, repeatable processes that strengthen organizations and communities. Through disciplined execution and continuous learning, I build lasting value across technology, real estate, and traditional business sectors.".to_string(),
            legacy_commitment: "I am dedicated to improving communities by providing sustainable solutions to personal and professional challenges, ensuring that knowledge and wisdom are preserved for posterity through comprehensive documentation and education. My leadership is characterized by respect, reliability, and an optimistic commitment to learning and teaching.".to_string(),
            operational_philosophy: "I balance innovation with proven fundamentals, applying lessons learned in FinTech and distributed architecture to build resilient systems that create lasting financial independence and community impact. Every decision reflects my commitment to serving future generations while honoring the wisdom of those who came before.".to_string(),
            core_values: vec![
                CoreValue::Honesty,
                CoreValue::Integrity, 
                CoreValue::Reliability,
                CoreValue::Loyalty,
                CoreValue::Service,
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CoreValue {
    Honesty,
    Integrity,
    Reliability,
    Loyalty,
    Service,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationalContext {
    pub mission: PersonalMissionStatement,
    pub departments: DepartmentRegistry,
    pub foundational_conversation: ConversationArchive,
    pub creation_timestamp: DateTime<Utc>,
    pub current_phase: OrganizationalPhase,
    pub financial_profile: super::financial::FinancialProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentRegistry {
    pub departments: HashMap<DepartmentType, DepartmentInfo>,
    pub active_count: usize,
    pub total_message_count: u64,
}

impl DepartmentRegistry {
    pub fn new() -> Self {
        Self {
            departments: HashMap::new(),
            active_count: 0,
            total_message_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentInfo {
    pub department_type: DepartmentType,
    pub current_mode: OperatingMode,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub message_count: u64,
    pub successful_actions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationArchive {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub archived_at: DateTime<Utc>,
    pub conversation_type: ConversationType,
    pub significance: ArchiveSignificance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConversationType {
    FoundationalArchitecture,
    RequirementsGathering,
    ImplementationPlanning,
    DecisionMaking,
    Review,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchiveSignificance {
    Critical,     // Foundational decisions, architecture
    Important,    // Major feature decisions
    Reference,    // Implementation details
    Historical,   // Context preservation
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrganizationalPhase {
    Bootstrap,
    DepartmentMaturation,
    OrganizationalIntegration,
    FullOperational,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DepartmentType {
    Statistics,
    Archive,
    Research,
    Operations,
    Product,
    Community,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperatingMode {
    Learning {
        observations_collected: usize,
        confidence_score: f32,
        days_in_learning: u32,
        validation_successes: u32,
    },
    Action {
        successful_decisions: usize,
        transition_date: DateTime<Utc>,
        performance_score: f32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionReadiness {
    pub data_threshold_met: bool,
    pub confidence_score: f32,
    pub validation_successes: u32,
    pub time_in_learning: chrono::Duration,
    pub ready_for_action: bool,
    pub blocking_factors: Vec<String>,
}

impl TransitionReadiness {
    pub fn evaluate_readiness(&self) -> bool {
        self.data_threshold_met 
            && self.confidence_score >= 0.7
            && self.validation_successes >= 5
            && self.time_in_learning.num_days() >= 14
            && self.blocking_factors.is_empty()
    }
}
