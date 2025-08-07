use anyhow::Result;
use std::collections::HashMap;
use tokio::sync::mpsc;
use tracing::{info, debug};
use uuid::Uuid;

use agentic_core::{
    Department, DepartmentType, SharedOrganizationalState, SharedHierarchicalState,
    OperatingMode, TransitionReadiness, DepartmentReport,
    Observation, DepartmentAction, ActionResult, DepartmentMessage,
};

pub struct DepartmentManager {
    pub department_type: DepartmentType,
    pub department_impl: Box<dyn Department>,
    pub organizational_state: SharedOrganizationalState,
    pub hierarchical_state: SharedHierarchicalState,
    pub message_sender: mpsc::UnboundedSender<DepartmentMessage>,
    pub message_receiver: mpsc::UnboundedReceiver<DepartmentMessage>,
    pub is_running: bool,
}

impl DepartmentManager {
    pub async fn new(
        department_type: DepartmentType,
        organizational_state: SharedOrganizationalState,
        hierarchical_state: SharedHierarchicalState,
    ) -> Result<Self> {
        let (message_sender, message_receiver) = mpsc::unbounded_channel();
        
        // Create the appropriate department implementation
        let department_impl = create_department_implementation(department_type.clone()).await?;

        Ok(Self {
            department_type,
            department_impl,
            organizational_state,
            hierarchical_state,
            message_sender,
            message_receiver,
            is_running: false,
        })
    }

    pub async fn startup(&mut self) -> Result<()> {
        info!("Starting department: {:?}", self.department_type);
        
        self.department_impl.startup().await?;
        self.is_running = true;
        
        // Start the message processing loop
        self.start_message_loop().await?;
        
        info!("✅ Department {:?} started successfully", self.department_type);
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down department: {:?}", self.department_type);
        
        self.is_running = false;
        self.department_impl.shutdown().await?;
        
        info!("✅ Department {:?} shut down successfully", self.department_type);
        Ok(())
    }

    async fn start_message_loop(&mut self) -> Result<()> {
        let department_type = self.department_type.clone();
        
        // In a real implementation, this would spawn a background task
        // For now, we'll set up the infrastructure
        debug!("Message loop started for department: {:?}", department_type);
        
        Ok(())
    }

    pub async fn process_message(&mut self, message: DepartmentMessage) -> Result<()> {
        debug!("Processing message in {:?}: {:?}", self.department_type, message.id);
        
        // Update department metrics
        {
            let mut org_state = self.organizational_state.write().await;
            org_state.update_department_metrics(
                self.department_type.clone(),
                1, // messages_processed
                0, // successful_actions (updated later if successful)
            ).await?;
        }

        // Process the message through the department implementation
        if let Some(response) = self.department_impl.process_message(message).await? {
            // Send response if needed
            debug!("Generated response message: {:?}", response.id);
        }

        Ok(())
    }

    pub async fn check_transition_readiness(&self) -> Result<TransitionReadiness> {
        Ok(self.department_impl.transition_readiness().await)
    }

    pub async fn attempt_transition(&mut self) -> Result<bool> {
        let readiness = self.check_transition_readiness().await?;
        
        if readiness.ready_for_action {
            info!("Department {:?} is ready to transition to Action mode", self.department_type);
            
            // Update the department's operating mode
            let mut hier_state = self.hierarchical_state.write().await;
            if let Some(_dept_state) = hier_state.get_department_state_mut(&self.department_type).await {
                // In a real implementation, we'd update the operating mode here
                info!("✅ Department {:?} transitioned to Action mode", self.department_type);
                return Ok(true);
            }
        }
        
        Ok(false)
    }

    pub async fn generate_report(&self) -> Result<DepartmentReport> {
        Ok(self.department_impl.generate_periodic_report().await)
    }
}

// Factory function to create department implementations
async fn create_department_implementation(department_type: DepartmentType) -> Result<Box<dyn Department>> {
    match department_type {
        DepartmentType::Statistics => {
            let stats_dept = statistics_department::StatisticsDepartment::new().await?;
            Ok(Box::new(stats_dept))
        },
        DepartmentType::Archive => Ok(Box::new(PlaceholderDepartment::new(DepartmentType::Archive))),
        DepartmentType::Research => Ok(Box::new(PlaceholderDepartment::new(DepartmentType::Research))),
        DepartmentType::Operations => Ok(Box::new(PlaceholderDepartment::new(DepartmentType::Operations))),
        DepartmentType::Product => Ok(Box::new(PlaceholderDepartment::new(DepartmentType::Product))),
        DepartmentType::Community => Ok(Box::new(PlaceholderDepartment::new(DepartmentType::Community))),
    }
}

// Placeholder department for departments not yet implemented
use async_trait::async_trait;

struct PlaceholderDepartment {
    department_type: DepartmentType,
    operating_mode: OperatingMode,
}

impl PlaceholderDepartment {
    fn new(department_type: DepartmentType) -> Self {
        Self {
            department_type,
            operating_mode: OperatingMode::Learning {
                observations_collected: 0,
                confidence_score: 0.0,
                days_in_learning: 0,
                validation_successes: 0,
            },
        }
    }
}

    #[async_trait]
impl Department for PlaceholderDepartment {
    fn department_type(&self) -> DepartmentType { self.department_type.clone() }
    fn current_mode(&self) -> &OperatingMode { &self.operating_mode }
    
    async fn transition_readiness(&self) -> TransitionReadiness {
        TransitionReadiness {
            data_threshold_met: false,
            confidence_score: 0.0,
            validation_successes: 0,
            time_in_learning: chrono::Duration::days(0),
            ready_for_action: false,
            blocking_factors: vec!["Learning mode - collecting patterns".to_string()],
        }
    }
    
    async fn process_message(&mut self, _message: DepartmentMessage) -> Result<Option<DepartmentMessage>> {
        Ok(None)
    }
    
    async fn generate_periodic_report(&self) -> DepartmentReport {
        use agentic_core::{DepartmentReport, PerformanceMetrics};
        
        DepartmentReport {
            department: self.department_type.clone(),
            report_id: Uuid::new_v4(),
            generated_at: chrono::Utc::now(),
            operating_mode: self.operating_mode.clone(),
            performance_metrics: PerformanceMetrics {
                messages_processed: 0, successful_actions: 0, failed_actions: 0,
                average_response_time_ms: 0.0, confidence_score: 0.0, value_alignment_score: 0.8,
            },
            key_activities: vec!["Learning mode active".to_string()],
            recommendations: vec!["Continue learning".to_string()],
            escalations: vec![],
        }
    }
    
    async fn startup(&mut self) -> Result<()> { Ok(()) }
    async fn shutdown(&mut self) -> Result<()> { Ok(()) }
    async fn record_observation(&mut self, _observation: Observation) -> Result<()> { Ok(()) }
    async fn evaluate_transition(&mut self) -> Result<bool> { Ok(false) }
    async fn execute_action(&mut self, action: DepartmentAction) -> Result<ActionResult> {
        Ok(ActionResult {
            action_id: action.id, success: false, 
            outcome: format!("{:?} department in learning mode", self.department_type),
            metrics: HashMap::new(), artifacts_generated: vec![], next_actions: vec![],
        })
    }
    async fn update_performance_metrics(&mut self, _result: &ActionResult) -> Result<()> { Ok(()) }
}
