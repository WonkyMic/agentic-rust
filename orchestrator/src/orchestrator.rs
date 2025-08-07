use anyhow::Result;
use std::collections::HashMap;
use tokio::sync::mpsc;
use tracing::{info, debug};
use uuid::Uuid;

use agentic_core::{
    SharedOrganizationalState, SharedHierarchicalState, DepartmentType,
    Decision, FIRECalculator, DepartmentMessage, MessageContent,
};

use crate::{BootstrapManager, DepartmentManager};

pub struct AgenticOrchestrator {
    pub organizational_state: SharedOrganizationalState,
    pub hierarchical_state: SharedHierarchicalState,
    pub department_managers: HashMap<DepartmentType, DepartmentManager>,
    pub message_router: MessageRouter,
    pub decision_engine: DecisionEngine,
}

impl AgenticOrchestrator {
    pub async fn from_bootstrap(bootstrap: BootstrapManager) -> Result<Self> {
        info!("Creating Agentic Orchestrator from bootstrap...");

        // Create department managers
        let mut department_managers = HashMap::new();
        for dept_type in [
            DepartmentType::Statistics,
            DepartmentType::Archive,
            DepartmentType::Research,
            DepartmentType::Operations,
            DepartmentType::Product,
            DepartmentType::Community,
        ] {
            let manager = DepartmentManager::new(
                dept_type.clone(),
                bootstrap.organizational_state.clone(),
                bootstrap.hierarchical_state.clone(),
            ).await?;
            department_managers.insert(dept_type, manager);
        }

        let orchestrator = Self {
            organizational_state: bootstrap.organizational_state,
            hierarchical_state: bootstrap.hierarchical_state,
            department_managers,
            message_router: MessageRouter::new(),
            decision_engine: DecisionEngine::new(),
        };

        info!("✅ Agentic Orchestrator created successfully");
        Ok(orchestrator)
    }

    pub async fn startup(&mut self) -> Result<()> {
        info!("Starting up Agentic Organization...");

        // Start all department managers
        for (dept_type, manager) in &mut self.department_managers {
            info!("Starting department: {:?}", dept_type);
            manager.startup().await?;
        }

        // Start message router
        self.message_router.start().await?;

        info!("🚀 Agentic Organization startup complete!");
        Ok(())
    }

    pub async fn process_user_input(&mut self, input: String) -> Result<String> {
        debug!("Processing user input: {}", input);

        // Create initial decision from user input (for future use)
        let _decision = Decision::new(
            input.clone(),
            0.7, // Default importance
            0.5, // Default urgency
            DepartmentType::Research, // Default proposer
        );

        // Add to decision matrix (future implementation)
        // {
        //     let mut org_state = self.organizational_state.write().await;
        //     org_state.decision_matrix.add_decision(decision.clone());
        // }

        // Route to appropriate department based on content analysis
        let target_department = self.analyze_input_for_routing(&input).await?;
        
        // Send message to department using new messaging system
        let content = MessageContent::Raw(serde_json::json!({
            "type": "decision_request",
            "content": input
        }));
        
        let message = DepartmentMessage::new_request(
            DepartmentType::Research,
            target_department.clone(),
            content
        );

        self.message_router.route_message(message).await?;

        Ok(format!("Processing request via {:?} department...", target_department))
    }

    async fn analyze_input_for_routing(&self, input: &str) -> Result<DepartmentType> {
        // Simple keyword-based routing - could be enhanced with NLP
        let input_lower = input.to_lowercase();
        
        if input_lower.contains("analyze") || input_lower.contains("data") || input_lower.contains("metrics") {
            Ok(DepartmentType::Statistics)
        } else if input_lower.contains("archive") || input_lower.contains("save") || input_lower.contains("document") {
            Ok(DepartmentType::Archive)
        } else if input_lower.contains("research") || input_lower.contains("learn") || input_lower.contains("study") {
            Ok(DepartmentType::Research)
        } else if input_lower.contains("execute") || input_lower.contains("process") || input_lower.contains("manage") {
            Ok(DepartmentType::Operations)
        } else if input_lower.contains("build") || input_lower.contains("create") || input_lower.contains("develop") {
            Ok(DepartmentType::Product)
        } else if input_lower.contains("community") || input_lower.contains("share") || input_lower.contains("family") {
            Ok(DepartmentType::Community)
        } else {
            // Default to Research for analysis
            Ok(DepartmentType::Research)
        }
    }

    pub async fn get_status_report(&self) -> Result<OrchestrationStatus> {
        let org_state = self.organizational_state.read().await;
        
        let mut department_status = HashMap::new();
        for (dept_type, _) in &self.department_managers {
            if let Some(dept_info) = org_state.context.departments.departments.get(dept_type) {
                department_status.insert(dept_type.clone(), dept_info.clone());
            }
        }

        let fire_progress = FIRECalculator::calculate_fire_progress(&org_state.context.financial_profile)?;

        Ok(OrchestrationStatus {
            current_phase: org_state.context.current_phase.clone(),
            department_status,
            fire_progress,
            total_decisions: org_state.performance_metrics.total_decisions_made,
            successful_outcomes: org_state.performance_metrics.successful_outcomes,
            mission_alignment: org_state.performance_metrics.mission_alignment_score,
        })
    }
}

pub struct MessageRouter {
    pub routing_table: HashMap<DepartmentType, mpsc::UnboundedSender<DepartmentMessage>>,
}

impl MessageRouter {
    pub fn new() -> Self {
        Self {
            routing_table: HashMap::new(),
        }
    }

    pub async fn start(&mut self) -> Result<()> {
        info!("Message router started");
        Ok(())
    }

    pub async fn route_message(&self, message: DepartmentMessage) -> Result<()> {
        debug!("Routing message from {:?} to {:?}", message.from, message.to);
        
        // In a full implementation, this would route to the actual department
        // For now, we'll log the routing
        info!("📨 Message routed: {:?} -> {:?}", message.from, message.to);
        
        Ok(())
    }
}

pub struct DecisionEngine {
    pub decision_history: Vec<Decision>,
}

impl DecisionEngine {
    pub fn new() -> Self {
        Self {
            decision_history: Vec::new(),
        }
    }

    pub async fn evaluate_decision(&mut self, decision: &Decision) -> Result<DecisionEvaluation> {
        // Evaluate decision against FIRE goals, mission alignment, etc.
        let fire_impact = self.assess_fire_impact(decision).await?;
        let mission_alignment = self.assess_mission_alignment(decision).await?;
        let risk_assessment = self.assess_risk(decision).await?;

        Ok(DecisionEvaluation {
            decision_id: decision.id,
            fire_impact,
            mission_alignment,
            risk_assessment,
            recommendation: self.generate_recommendation(decision).await?,
        })
    }

    async fn assess_fire_impact(&self, _decision: &Decision) -> Result<f32> {
        // Placeholder - would integrate with FIRECalculator
        Ok(0.5)
    }

    async fn assess_mission_alignment(&self, decision: &Decision) -> Result<f32> {
        Ok(decision.alignment_score)
    }

    async fn assess_risk(&self, _decision: &Decision) -> Result<f32> {
        // Placeholder risk assessment
        Ok(0.3)
    }

    async fn generate_recommendation(&self, _decision: &Decision) -> Result<String> {
        Ok("Proceed with caution - monitor financial impact".to_string())
    }
}

// Supporting types
#[derive(Debug)]
pub struct OrchestrationStatus {
    pub current_phase: agentic_core::OrganizationalPhase,
    pub department_status: HashMap<DepartmentType, agentic_core::DepartmentInfo>,
    pub fire_progress: agentic_core::FIREProgress,
    pub total_decisions: u64,
    pub successful_outcomes: u64,
    pub mission_alignment: f32,
}

#[derive(Debug)]
pub struct DecisionEvaluation {
    pub decision_id: Uuid,
    pub fire_impact: f32,
    pub mission_alignment: f32,
    pub risk_assessment: f32,
    pub recommendation: String,
}
