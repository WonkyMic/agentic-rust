use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use super::super::DepartmentType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EisenhowerMatrix {
    pub urgent_important: Vec<Decision>,      // Do First (Quadrant 1)
    pub not_urgent_important: Vec<Decision>, // Schedule (Quadrant 2)
    pub urgent_not_important: Vec<Decision>, // Delegate (Quadrant 3)
    pub not_urgent_not_important: Vec<Decision>, // Eliminate (Quadrant 4)
    pub last_updated: DateTime<Utc>,
}

impl Default for EisenhowerMatrix {
    fn default() -> Self {
        Self {
            urgent_important: vec![],
            not_urgent_important: vec![],
            urgent_not_important: vec![],
            not_urgent_not_important: vec![],
            last_updated: Utc::now(),
        }
    }
}

impl EisenhowerMatrix {
    pub fn add_decision(&mut self, decision: Decision) {
        let quadrant = decision.get_quadrant();
        match quadrant {
            DecisionQuadrant::UrgentImportant => self.urgent_important.push(decision),
            DecisionQuadrant::NotUrgentImportant => self.not_urgent_important.push(decision),
            DecisionQuadrant::UrgentNotImportant => self.urgent_not_important.push(decision),
            DecisionQuadrant::NotUrgentNotImportant => self.not_urgent_not_important.push(decision),
        }
        self.last_updated = Utc::now();
    }
    
    pub fn get_next_actions(&self) -> Vec<&Decision> {
        // Priority order: Urgent+Important, then Important+NotUrgent
        let mut actions = Vec::new();
        actions.extend(&self.urgent_important);
        actions.extend(self.not_urgent_important.iter().take(3)); // Limit scheduling queue
        actions
    }
    
    pub fn remove_decision(&mut self, decision_id: Uuid) -> Option<Decision> {
        // Try each quadrant
        if let Some(pos) = self.urgent_important.iter().position(|d| d.id == decision_id) {
            Some(self.urgent_important.remove(pos))
        } else if let Some(pos) = self.not_urgent_important.iter().position(|d| d.id == decision_id) {
            Some(self.not_urgent_important.remove(pos))
        } else if let Some(pos) = self.urgent_not_important.iter().position(|d| d.id == decision_id) {
            Some(self.urgent_not_important.remove(pos))
        } else if let Some(pos) = self.not_urgent_not_important.iter().position(|d| d.id == decision_id) {
            Some(self.not_urgent_not_important.remove(pos))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    pub id: Uuid,
    pub description: String,
    pub importance_score: f32,    // 0.0-1.0
    pub urgency_score: f32,       // 0.0-1.0
    pub financial_impact: FinancialImpact,
    pub community_impact: CommunityImpact,
    pub alignment_score: f32,     // Alignment with mission (0.0-1.0)
    pub proposed_by: DepartmentType,
    pub requires_statistics_review: bool,
    pub fire_foo_impact: FIREFOOImpact,
    pub created_at: DateTime<Utc>,
    pub deadline: Option<DateTime<Utc>>,
}

impl Decision {
    pub fn new(
        description: String,
        importance: f32,
        urgency: f32,
        proposed_by: DepartmentType,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            description,
            importance_score: importance.clamp(0.0, 1.0),
            urgency_score: urgency.clamp(0.0, 1.0),
            financial_impact: FinancialImpact::Neutral,
            community_impact: CommunityImpact::Neutral,
            alignment_score: 0.5, // Default neutral alignment
            proposed_by,
            requires_statistics_review: false,
            fire_foo_impact: FIREFOOImpact::None,
            created_at: Utc::now(),
            deadline: None,
        }
    }
    
    pub fn get_quadrant(&self) -> DecisionQuadrant {
        let urgent_threshold = 0.6;
        let important_threshold = 0.6;
        
        match (self.urgency_score >= urgent_threshold, self.importance_score >= important_threshold) {
            (true, true) => DecisionQuadrant::UrgentImportant,
            (false, true) => DecisionQuadrant::NotUrgentImportant,
            (true, false) => DecisionQuadrant::UrgentNotImportant,
            (false, false) => DecisionQuadrant::NotUrgentNotImportant,
        }
    }
    
    pub fn calculate_priority_score(&self) -> f32 {
        // Weighted priority calculation
        let base_score = (self.importance_score * 0.6) + (self.urgency_score * 0.4);
        let alignment_bonus = self.alignment_score * 0.2;
        let financial_modifier = match self.financial_impact {
            FinancialImpact::HighPositive => 0.3,
            FinancialImpact::MediumPositive => 0.15,
            FinancialImpact::LowPositive => 0.05,
            FinancialImpact::Neutral => 0.0,
            FinancialImpact::LowNegative => -0.05,
            FinancialImpact::MediumNegative => -0.15,
            FinancialImpact::HighNegative => -0.3,
        };
        
        (base_score + alignment_bonus + financial_modifier).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DecisionQuadrant {
    UrgentImportant,      // Do First
    NotUrgentImportant,   // Schedule  
    UrgentNotImportant,   // Delegate
    NotUrgentNotImportant, // Eliminate
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FinancialImpact {
    HighPositive,   // Significantly advances FIRE goals
    MediumPositive, // Moderately advances FIRE goals
    LowPositive,    // Slightly advances FIRE goals
    Neutral,        // No significant financial impact
    LowNegative,    // Minor cost/delay to FIRE goals
    MediumNegative, // Moderate cost/delay to FIRE goals
    HighNegative,   // Significant cost/delay to FIRE goals
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommunityImpact {
    HighPositive,   // Significant community benefit
    MediumPositive, // Moderate community benefit
    LowPositive,    // Minor community benefit
    Neutral,        // No community impact
    LowNegative,    // Minor community concern
    MediumNegative, // Moderate community concern
    HighNegative,   // Significant community concern
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FIREFOOImpact {
    None,
    AdvancesFOOStep,      // Helps progress to next FOO step
    IncreasesSavingsRate, // Improves monthly savings
    ReducesExpenses,      // Lowers monthly expenses
    IncreasesIncome,      // New revenue stream
    DelaysFIRE,          // Pushes back retirement timeline
}
