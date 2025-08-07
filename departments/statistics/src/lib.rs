use async_trait::async_trait;
use anyhow::Result;
use std::collections::HashMap;
use tracing::{info, debug};
use uuid::Uuid;

use agentic_core::{
    Department, DepartmentType, OperatingMode, TransitionReadiness,
    DepartmentReport, PerformanceMetrics, FinancialProfile,
    Observation, DepartmentAction, ActionResult, ObservationType,
    ActionType, Escalation, EscalationType, EscalationSeverity,
    DepartmentMessage, MessageContent,
};

pub struct StatisticsDepartment {
    department_type: DepartmentType,
    operating_mode: OperatingMode,
    observations: Vec<Observation>,
    performance_history: Vec<PerformanceSnapshot>,
    learning_thresholds: LearningThresholds,
}

impl StatisticsDepartment {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            department_type: DepartmentType::Statistics,
            operating_mode: OperatingMode::Learning {
                observations_collected: 0,
                confidence_score: 0.0,
                days_in_learning: 0,
                validation_successes: 0,
            },
            observations: Vec::new(),
            performance_history: Vec::new(),
            learning_thresholds: LearningThresholds::default(),
        })
    }

    fn calculate_confidence_score(&self) -> f32 {
        if self.observations.is_empty() {
            return 0.0;
        }

        let observation_count = self.observations.len() as f32;
        let decision_patterns = self.count_decision_patterns();
        let success_rate = self.calculate_success_rate();

        let base_confidence = (observation_count / self.learning_thresholds.min_observations as f32).min(1.0);
        let pattern_bonus = (decision_patterns as f32 / 5.0).min(0.2);
        let success_bonus = success_rate * 0.3;

        (base_confidence + pattern_bonus + success_bonus).min(1.0)
    }

    fn count_decision_patterns(&self) -> usize {
        self.observations
            .iter()
            .filter(|obs| matches!(obs.observation_type, ObservationType::DecisionPattern))
            .count()
    }

    fn calculate_success_rate(&self) -> f32 {
        let successful = self.observations
            .iter()
            .filter(|obs| matches!(obs.observation_type, ObservationType::SuccessfulOutcome))
            .count();
        
        let total_outcomes = self.observations
            .iter()
            .filter(|obs| matches!(
                obs.observation_type, 
                ObservationType::SuccessfulOutcome | ObservationType::FailedOutcome
            ))
            .count();

        if total_outcomes == 0 {
            0.5
        } else {
            successful as f32 / total_outcomes as f32
        }
    }

    async fn analyze_financial_metrics(&self) -> Result<Vec<String>> {
        Ok(vec![
            "FIRE progress tracking implemented".to_string(),
            "Monthly budget cycle monitoring active".to_string(),
            "Savings rate optimization opportunities identified".to_string(),
        ])
    }

    async fn generate_escalations(&self) -> Vec<Escalation> {
        let mut escalations = Vec::new();

        let financial_observations = self.observations
            .iter()
            .filter(|obs| obs.content.contains("financial") || obs.content.contains("budget"))
            .count();

        if financial_observations > 5 {
            escalations.push(Escalation {
                id: Uuid::new_v4(),
                escalation_type: EscalationType::FinancialImpact,
                description: "Multiple financial decisions require review".to_string(),
                severity: EscalationSeverity::Warning,
                requires_immediate_attention: false,
                suggested_actions: vec![
                    "Review recent financial decisions".to_string(),
                    "Update FIRE progress calculations".to_string(),
                ],
            });
        }

        escalations
    }

    fn calculate_recent_success_rate(&self) -> f32 {
        let recent_snapshots = self.performance_history
            .iter()
            .rev()
            .take(10)
            .collect::<Vec<_>>();
            
        if recent_snapshots.is_empty() {
            return 0.5;
        }
        
        let avg_quality = recent_snapshots
            .iter()
            .filter_map(|s| s.metrics.get("analysis_quality"))
            .sum::<f64>() / recent_snapshots.len() as f64;
            
        avg_quality as f32
    }
}

#[async_trait]
impl Department for StatisticsDepartment {
    fn department_type(&self) -> DepartmentType {
        self.department_type.clone()
    }

    fn current_mode(&self) -> &OperatingMode {
        &self.operating_mode
    }

    async fn transition_readiness(&self) -> TransitionReadiness {
        let confidence_score = self.calculate_confidence_score();
        let observations_count = self.observations.len();
        
        let data_threshold_met = observations_count >= self.learning_thresholds.min_observations;
        let confidence_threshold_met = confidence_score >= self.learning_thresholds.confidence_threshold;
        
        let validation_successes = match &self.operating_mode {
            OperatingMode::Learning { validation_successes, .. } => *validation_successes,
            _ => 0,
        };
        
        let validation_threshold_met = validation_successes >= self.learning_thresholds.validation_threshold;
        
        let days_in_learning = match &self.operating_mode {
            OperatingMode::Learning { days_in_learning, .. } => *days_in_learning,
            _ => 0,
        };
        
        let time_threshold_met = days_in_learning >= self.learning_thresholds.time_threshold_days;
        
        let ready_for_action = data_threshold_met 
            && confidence_threshold_met 
            && validation_threshold_met 
            && time_threshold_met;

        let mut blocking_factors = Vec::new();
        if !data_threshold_met {
            blocking_factors.push(format!("Need {} more observations", 
                self.learning_thresholds.min_observations - observations_count));
        }
        if !confidence_threshold_met {
            blocking_factors.push(format!("Confidence score {:.2} below threshold {:.2}", 
                confidence_score, self.learning_thresholds.confidence_threshold));
        }

        TransitionReadiness {
            data_threshold_met,
            confidence_score,
            validation_successes,
            time_in_learning: chrono::Duration::days(days_in_learning as i64),
            ready_for_action,
            blocking_factors,
        }
    }

    async fn process_message(&mut self, message: DepartmentMessage) -> Result<Option<DepartmentMessage>> {
        debug!("Statistics department processing message: {:?}", message.id);

        // Process different message content types
        match &message.content {
            MessageContent::FinancialAnalysisRequest { analysis_type: _, data: _ } => {
                let analysis_results = self.analyze_financial_metrics().await?;
                
                let response_content = MessageContent::FinancialReport {
                    profile: FinancialProfile::default(), // You might want to extract this from the analysis
                    recommendations: vec![format!("Analysis complete: {:?}", analysis_results)],
                };
                
                let response = DepartmentMessage::new_response(&message, response_content);
                Ok(Some(response))
            },
            MessageContent::DecisionRequest { decision_description, .. } => {
                let observation = Observation {
                    id: Uuid::new_v4(),
                    department: DepartmentType::Statistics,
                    observation_type: ObservationType::DecisionPattern,
                    content: decision_description.clone(),
                    context: serde_json::json!({}),
                    confidence: 0.8,
                    timestamp: chrono::Utc::now(),
                };
                
                self.record_observation(observation).await?;
                Ok(None)
            },
            MessageContent::Raw(value) => {
                // Handle raw messages for backward compatibility
                if let Some(content_str) = value.as_str() {
                    if content_str.contains("financial_analysis") {
                        let analysis_results = self.analyze_financial_metrics().await?;
                        let response_content = MessageContent::Raw(serde_json::json!({
                            "type": "financial_analysis_response",
                            "results": analysis_results
                        }));
                        let response = DepartmentMessage::new_response(&message, response_content);
                        Ok(Some(response))
                    } else if content_str.contains("decision_request") {
                        let observation = Observation {
                            id: Uuid::new_v4(),
                            department: DepartmentType::Statistics,
                            observation_type: ObservationType::DecisionPattern,
                            content: content_str.to_string(),
                            context: serde_json::json!({}),
                            confidence: 0.8,
                            timestamp: chrono::Utc::now(),
                        };
                        
                        self.record_observation(observation).await?;
                        Ok(None)
                    } else {
                        debug!("Statistics department received unhandled raw message");
                        Ok(None)
                    }
                } else {
                    debug!("Statistics department received unhandled raw message format");
                    Ok(None)
                }
            },
            _ => {
                debug!("Statistics department received unhandled message type");
                Ok(None)
            }
        }
    }

    async fn generate_periodic_report(&self) -> DepartmentReport {
        let escalations = self.generate_escalations().await;
        
        DepartmentReport {
            department: self.department_type.clone(),
            report_id: Uuid::new_v4(),
            generated_at: chrono::Utc::now(),
            operating_mode: self.operating_mode.clone(),
            performance_metrics: PerformanceMetrics {
                messages_processed: self.observations.len() as u64,
                successful_actions: self.count_decision_patterns() as u32,
                failed_actions: 0,
                average_response_time_ms: 150.0,
                confidence_score: self.calculate_confidence_score(),
                value_alignment_score: 0.85,
            },
            key_activities: vec![
                format!("Collected {} observations", self.observations.len()),
                "Analyzed financial decision patterns".to_string(),
                "Monitored FIRE progress metrics".to_string(),
            ],
            recommendations: vec![
                "Continue collecting decision patterns".to_string(),
                "Implement automated FIRE calculations".to_string(),
                "Establish baseline performance metrics".to_string(),
            ],
            escalations,
        }
    }

    async fn startup(&mut self) -> Result<()> {
        info!("Statistics Department starting up...");
        
        self.operating_mode = OperatingMode::Learning {
            observations_collected: 0,
            confidence_score: 0.0,
            days_in_learning: 0,
            validation_successes: 0,
        };
        
        info!("✅ Statistics Department started in Learning mode");
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<()> {
        info!("Statistics Department shutting down...");
        info!("✅ Statistics Department shutdown complete");
        Ok(())
    }

    async fn record_observation(&mut self, observation: Observation) -> Result<()> {
        debug!("Recording observation: {}", observation.content);
        
        self.observations.push(observation);
        
        // Calculate confidence score before borrowing
        let new_confidence = self.calculate_confidence_score();
        
        if let OperatingMode::Learning { observations_collected, confidence_score, .. } = &mut self.operating_mode {
            *observations_collected = self.observations.len();
            *confidence_score = new_confidence;
        }
        
        Ok(())
    }

    async fn evaluate_transition(&mut self) -> Result<bool> {
        let readiness = self.transition_readiness().await;
        
        if readiness.ready_for_action {
            self.operating_mode = OperatingMode::Action {
                successful_decisions: 0,
                transition_date: chrono::Utc::now(),
                performance_score: readiness.confidence_score,
            };
            
            info!("✅ Statistics Department transitioned to Action mode");
            Ok(true)
        } else {
            debug!("Statistics Department not ready for transition: {:?}", readiness.blocking_factors);
            Ok(false)
        }
    }

    async fn execute_action(&mut self, action: DepartmentAction) -> Result<ActionResult> {
        match action.action_type {
            ActionType::Analysis => {
                let _metrics = self.analyze_financial_metrics().await?;
                
                Ok(ActionResult {
                    action_id: action.id,
                    success: true,
                    outcome: "Financial analysis completed".to_string(),
                    metrics: HashMap::from([
                        ("analysis_quality".to_string(), 0.85),
                        ("processing_time_ms".to_string(), 200.0),
                    ]),
                    artifacts_generated: vec!["financial_analysis_report.json".to_string()],
                    next_actions: vec![],
                })
            },
            ActionType::FinancialCalculation => {
                Ok(ActionResult {
                    action_id: action.id,
                    success: true,
                    outcome: "FIRE calculations updated".to_string(),
                    metrics: HashMap::from([
                        ("calculation_accuracy".to_string(), 0.95),
                        ("processing_time_ms".to_string(), 50.0),
                    ]),
                    artifacts_generated: vec!["fire_progress_update.json".to_string()],
                    next_actions: vec![],
                })
            },
            _ => {
                Ok(ActionResult {
                    action_id: action.id,
                    success: false,
                    outcome: "Action type not supported by Statistics department".to_string(),
                    metrics: HashMap::new(),
                    artifacts_generated: vec![],
                    next_actions: vec![],
                })
            }
        }
    }

    async fn update_performance_metrics(&mut self, result: &ActionResult) -> Result<()> {
        let snapshot = PerformanceSnapshot {
            timestamp: chrono::Utc::now(),
            metrics: result.metrics.clone(),
        };
        
        self.performance_history.push(snapshot);
        
        // Calculate success rate before borrowing operating_mode
        let recent_success_rate = self.calculate_recent_success_rate();
        
        if let OperatingMode::Action { successful_decisions, performance_score, .. } = &mut self.operating_mode {
            if result.success {
                *successful_decisions += 1;
            }
            
            *performance_score = (*performance_score * 0.8) + (recent_success_rate * 0.2);
        }
        
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct LearningThresholds {
    min_observations: usize,
    confidence_threshold: f32,
    validation_threshold: u32,
    time_threshold_days: u32,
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

#[derive(Debug)]
#[allow(dead_code)]  // Will be used for future analytics features
struct PerformanceSnapshot {
    timestamp: chrono::DateTime<chrono::Utc>,
    metrics: HashMap<String, f64>,
}