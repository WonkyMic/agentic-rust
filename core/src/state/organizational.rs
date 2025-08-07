use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

use super::super::{
    OrganizationalContext, PersonalMissionStatement, FinancialProfile,
    CharacterDevelopment, DepartmentRegistry, 
    ConversationArchive, OrganizationalPhase, DepartmentType, DepartmentInfo,
    ConversationType, ArchiveSignificance, OperatingMode,
};

pub type SharedOrganizationalState = Arc<RwLock<OrganizationalState>>;

#[derive(Debug)]
pub struct OrganizationalState {
    pub context: OrganizationalContext,
    // pub decision_matrix: EisenhowerMatrix, // Will be added when EisenhowerMatrix is implemented
    pub character_development: CharacterDevelopment,
    pub conversation_history: Vec<ConversationArchive>,
    pub session_data: HashMap<Uuid, SessionData>,
    pub performance_metrics: OrganizationalMetrics,
}

impl OrganizationalState {
    pub fn new() -> Self {
        let context = OrganizationalContext {
            mission: PersonalMissionStatement::default(),
            departments: DepartmentRegistry::new(),
            foundational_conversation: Self::create_foundational_archive(),
            creation_timestamp: Utc::now(),
            current_phase: OrganizationalPhase::Bootstrap,
            financial_profile: FinancialProfile::default(),
        };

        Self {
            context,
            // decision_matrix: EisenhowerMatrix::default(), // Will be added when EisenhowerMatrix is implemented
            character_development: CharacterDevelopment::default(),
            conversation_history: vec![],
            session_data: HashMap::new(),
            performance_metrics: OrganizationalMetrics::default(),
        }
    }

    pub fn create_shared() -> SharedOrganizationalState {
        Arc::new(RwLock::new(Self::new()))
    }

    fn create_foundational_archive() -> ConversationArchive {
        ConversationArchive {
            id: Uuid::new_v4(),
            title: "Foundational Organizational Architecture Discussion".to_string(),
            content: "This foundational conversation establishes the organizational DNA and architectural decisions.".to_string(),
            archived_at: Utc::now(),
            conversation_type: ConversationType::FoundationalArchitecture,
            significance: ArchiveSignificance::Critical,
        }
    }

    pub async fn initialize_departments(&mut self) -> Result<()> {
        let departments = vec![
            DepartmentType::Statistics,
            DepartmentType::Archive,
            DepartmentType::Research,
            DepartmentType::Operations,
            DepartmentType::Product,
            DepartmentType::Community,
        ];

        for dept_type in departments {
            let dept_info = DepartmentInfo {
                department_type: dept_type.clone(),
                current_mode: OperatingMode::Learning {
                    observations_collected: 0,
                    confidence_score: 0.0,
                    days_in_learning: 0,
                    validation_successes: 0,
                },
                created_at: Utc::now(),
                last_activity: Utc::now(),
                message_count: 0,
                successful_actions: 0,
            };

            self.context.departments.departments.insert(dept_type, dept_info);
        }

        self.context.departments.active_count = self.context.departments.departments.len();
        Ok(())
    }

    pub async fn archive_conversation(&mut self, conversation: ConversationArchive) -> Result<()> {
        self.conversation_history.push(conversation);
        Ok(())
    }

    pub async fn update_financial_profile(&mut self, profile: FinancialProfile) -> Result<()> {
        self.context.financial_profile = profile;
        self.performance_metrics.last_financial_update = Utc::now();
        Ok(())
    }

    pub async fn record_milestone(&mut self, milestone: super::super::Accomplishment) -> Result<()> {
        self.character_development.professional_accomplishments.push(milestone);
        self.character_development.last_cv_update = Utc::now();
        Ok(())
    }

    pub async fn get_department_info(&self, dept_type: &DepartmentType) -> Option<&DepartmentInfo> {
        self.context.departments.departments.get(dept_type)
    }

    pub async fn update_department_metrics(&mut self, dept_type: DepartmentType, messages_processed: u64, successful_actions: u32) -> Result<()> {
        if let Some(dept_info) = self.context.departments.departments.get_mut(&dept_type) {
            dept_info.message_count += messages_processed;
            dept_info.successful_actions += successful_actions;
            dept_info.last_activity = Utc::now();
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct SessionData {
    pub session_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub context: serde_json::Value,
    pub active_tasks: Vec<String>,
    pub temporary_data: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationalMetrics {
    pub total_decisions_made: u64,
    pub successful_outcomes: u64,
    pub failed_outcomes: u64,
    pub average_decision_time_seconds: u64,
    pub mission_alignment_score: f32,
    pub fire_progress_percentage: f32,
    pub cv_milestones_achieved: u32,
    pub last_financial_update: DateTime<Utc>,
    pub last_cv_update: DateTime<Utc>,
}

impl Default for OrganizationalMetrics {
    fn default() -> Self {
        Self {
            total_decisions_made: 0,
            successful_outcomes: 0,
            failed_outcomes: 0,
            average_decision_time_seconds: 0,
            mission_alignment_score: 0.8, // Start optimistic
            fire_progress_percentage: 0.0,
            cv_milestones_achieved: 0,
            last_financial_update: Utc::now(),
            last_cv_update: Utc::now(),
        }
    }
}
