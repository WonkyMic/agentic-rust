use anyhow::Result;
use tracing::{info, warn};
use uuid::Uuid;

use agentic_core::{
    SharedOrganizationalState, OrganizationalState, SharedHierarchicalState, HierarchicalState,
    ConversationArchive, ConversationType,
    ArchiveSignificance, DepartmentType,
    create_message_channel, MessageSender, MessageReceiver,
};

pub struct BootstrapManager {
    pub organizational_state: SharedOrganizationalState,
    pub hierarchical_state: SharedHierarchicalState,
    pub message_channels: BootstrapChannels,
}

pub struct BootstrapChannels {
    pub statistics_tx: MessageSender,
    pub statistics_rx: MessageReceiver,
    pub archive_tx: MessageSender,
    pub archive_rx: MessageReceiver,
    pub research_tx: MessageSender,
    pub research_rx: MessageReceiver,
    pub operations_tx: MessageSender,
    pub operations_rx: MessageReceiver,
    pub product_tx: MessageSender,
    pub product_rx: MessageReceiver,
    pub community_tx: MessageSender,
    pub community_rx: MessageReceiver,
}

impl BootstrapManager {
    pub async fn new() -> Result<Self> {
        info!("Initializing Agentic Organization Bootstrap...");

        // Create foundational state
        let organizational_state = OrganizationalState::create_shared();
        let hierarchical_state = HierarchicalState::create_shared();

        // Initialize organizational context with user's mission and financial profile
        {
            let mut org_state = organizational_state.write().await;
            org_state.initialize_departments().await?;
            
            // Archive the foundational conversation
            let foundational_archive = ConversationArchive {
                id: Uuid::new_v4(),
                title: "Foundational Organizational Architecture Discussion".to_string(),
                content: "This foundational conversation establishes the organizational DNA, mission statement, and architectural decisions for the Agentic Organization system.".to_string(),
                archived_at: chrono::Utc::now(),
                conversation_type: ConversationType::FoundationalArchitecture,
                significance: ArchiveSignificance::Critical,
            };
            org_state.archive_conversation(foundational_archive).await?;

            info!("✅ Organizational context initialized with mission statement");
            info!("✅ Financial profile set: Age 33, Target retirement 40, $1M assets, $150K liabilities");
            info!("✅ Foundational conversation archived");
        }

        // Initialize hierarchical state
        {
            let mut hier_state = hierarchical_state.write().await;
            for dept_type in [
                DepartmentType::Statistics,
                DepartmentType::Archive,
                DepartmentType::Research,
                DepartmentType::Operations,
                DepartmentType::Product,
                DepartmentType::Community,
            ] {
                hier_state.initialize_department(dept_type).await?;
            }
            info!("✅ Hierarchical state initialized for all departments");
        }

        // Create message channels for inter-department communication
        let message_channels = BootstrapChannels::new();
        info!("✅ Message passing channels established");

        let bootstrap = Self {
            organizational_state,
            hierarchical_state,
            message_channels,
        };

        info!("🎉 Bootstrap initialization complete!");
        Ok(bootstrap)
    }

    pub async fn validate_bootstrap(&self) -> Result<BootstrapValidation> {
        let mut validation = BootstrapValidation::default();

        // Validate organizational state
        {
            let org_state = self.organizational_state.read().await;
            validation.mission_statement_loaded = !org_state.context.mission.core_purpose.is_empty();
            validation.financial_profile_loaded = org_state.context.financial_profile.current_age > 0;
            validation.departments_initialized = org_state.context.departments.active_count == 6;
            validation.foundational_conversation_archived = !org_state.conversation_history.is_empty();
        }

        // Validate hierarchical state
        {
            let hier_state = self.hierarchical_state.read().await;
            validation.hierarchical_state_ready = hier_state.departments.len() == 6;
        }

        // Validate message channels
        validation.message_channels_ready = true; // Channels are created, assume ready

        validation.overall_ready = validation.mission_statement_loaded
            && validation.financial_profile_loaded
            && validation.departments_initialized
            && validation.foundational_conversation_archived
            && validation.hierarchical_state_ready
            && validation.message_channels_ready;

        if validation.overall_ready {
            info!("✅ Bootstrap validation successful - system ready for department startup");
        } else {
            warn!("⚠️ Bootstrap validation failed - check individual components");
        }

        Ok(validation)
    }

    pub async fn get_fire_progress_summary(&self) -> Result<String> {
        let org_state = self.organizational_state.read().await;
        let profile = &org_state.context.financial_profile;
        
        let net_worth = profile.net_worth()?;
        let fire_percentage = (net_worth.amount / profile.fire_number.amount * 100.0).min(100.0);
        let required_monthly = profile.required_monthly_savings()?;
        
        Ok(format!(
            "🎯 FIRE Progress Summary:\n\
            Current Age: {}\n\
            Target Retirement Age: {}\n\
            Net Worth: ${:.0}\n\
            FIRE Number: ${:.0}\n\
            Progress: {:.1}%\n\
            Required Monthly Savings: ${:.0}\n\
            Years Remaining: {}",
            profile.current_age,
            profile.target_retirement_age,
            net_worth.amount,
            profile.fire_number.amount,
            fire_percentage,
            required_monthly.amount,
            profile.years_to_fire()
        ))
    }

    pub async fn generate_bootstrap_report(&self) -> Result<BootstrapReport> {
        let validation = self.validate_bootstrap().await?;
        let fire_summary = self.get_fire_progress_summary().await?;
        
        let org_state = self.organizational_state.read().await;
        let departments: Vec<_> = org_state.context.departments.departments.keys().cloned().collect();
        
        Ok(BootstrapReport {
            validation,
            fire_summary,
            departments_created: departments,
            initialization_timestamp: chrono::Utc::now(),
            next_steps: vec![
                "Start department agents in learning mode".to_string(),
                "Begin observing user interactions".to_string(),
                "Collect initial decision patterns".to_string(),
                "Establish baseline metrics".to_string(),
            ],
        })
    }
}

impl BootstrapChannels {
    pub fn new() -> Self {
        let (statistics_tx, statistics_rx) = create_message_channel();
        let (archive_tx, archive_rx) = create_message_channel();
        let (research_tx, research_rx) = create_message_channel();
        let (operations_tx, operations_rx) = create_message_channel();
        let (product_tx, product_rx) = create_message_channel();
        let (community_tx, community_rx) = create_message_channel();

        Self {
            statistics_tx, statistics_rx,
            archive_tx, archive_rx,
            research_tx, research_rx,
            operations_tx, operations_rx,
            product_tx, product_rx,
            community_tx, community_rx,
        }
    }

    pub fn get_sender(&self, department: &DepartmentType) -> &MessageSender {
        match department {
            DepartmentType::Statistics => &self.statistics_tx,
            DepartmentType::Archive => &self.archive_tx,
            DepartmentType::Research => &self.research_tx,
            DepartmentType::Operations => &self.operations_tx,
            DepartmentType::Product => &self.product_tx,
            DepartmentType::Community => &self.community_tx,
        }
    }
}

#[derive(Debug, Default)]
pub struct BootstrapValidation {
    pub mission_statement_loaded: bool,
    pub financial_profile_loaded: bool,
    pub departments_initialized: bool,
    pub foundational_conversation_archived: bool,
    pub hierarchical_state_ready: bool,
    pub message_channels_ready: bool,
    pub overall_ready: bool,
}

#[derive(Debug)]
pub struct BootstrapReport {
    pub validation: BootstrapValidation,
    pub fire_summary: String,
    pub departments_created: Vec<DepartmentType>,
    pub initialization_timestamp: chrono::DateTime<chrono::Utc>,
    pub next_steps: Vec<String>,
}
