use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::collections::HashMap;
use super::organizational::CoreValue;
use super::financial::Money;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterDevelopment {
    pub professional_accomplishments: Vec<Accomplishment>,
    pub technologies_learned: Vec<TechnologySkill>,
    pub community_contributions: Vec<CommunityContribution>,
    pub core_value_metrics: HashMap<CoreValue, ValueMetric>,
    pub cv_milestones: Vec<CVMilestone>,
    pub last_cv_update: DateTime<Utc>,
}

impl Default for CharacterDevelopment {
    fn default() -> Self {
        let mut core_value_metrics = HashMap::new();
        for value in [CoreValue::Honesty, CoreValue::Integrity, CoreValue::Reliability, CoreValue::Loyalty, CoreValue::Service] {
            core_value_metrics.insert(value, ValueMetric::default());
        }
        
        Self {
            professional_accomplishments: vec![],
            technologies_learned: vec![],
            community_contributions: vec![],
            core_value_metrics,
            cv_milestones: vec![],
            last_cv_update: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Accomplishment {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub completion_date: DateTime<Utc>,
    pub impact_level: ImpactLevel,
    pub technologies_used: Vec<String>,
    pub quantifiable_results: Option<String>,
    pub financial_impact: Option<Money>,
    pub milestone_type: MilestoneType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MilestoneType {
    ShippedFeature {
        feature_name: String,
        users_impacted: Option<u64>,
    },
    LearnedTechnology {
        technology: String,
        proficiency_level: ProficiencyLevel,
        certification: Option<String>,
    },
    CommunityContribution {
        contribution_type: String,
        reach: Option<u64>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProficiencyLevel {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImpactLevel {
    Personal,
    Team,
    Organizational,
    Community,
    Industry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnologySkill {
    pub id: Uuid,
    pub technology: String,
    pub proficiency_level: ProficiencyLevel,
    pub learned_date: DateTime<Utc>,
    pub last_used: DateTime<Utc>,
    pub projects_used_in: Vec<String>,
    pub certifications: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityContribution {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub contribution_date: DateTime<Utc>,
    pub platform: String, // GitHub, Stack Overflow, Blog, Speaking, etc.
    pub reach: Option<u64>,
    pub impact_metrics: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueMetric {
    pub current_score: f32,  // 0.0-1.0
    pub trend: ValueTrend,
    pub supporting_evidence: Vec<String>,
    pub last_assessment: DateTime<Utc>,
}

impl Default for ValueMetric {
    fn default() -> Self {
        Self {
            current_score: 0.8, // Start with strong baseline
            trend: ValueTrend::Stable,
            supporting_evidence: vec![],
            last_assessment: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValueTrend {
    Improving,
    Stable,
    Declining,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CVMilestone {
    pub id: Uuid,
    pub milestone_type: CVMilestoneType,
    pub achieved_date: DateTime<Utc>,
    pub description: String,
    pub cv_impact: String, // How this should appear on CV
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CVMilestoneType {
    TechnicalAchievement,
    LeadershipRole,
    ProjectCompletion,
    CommunityRecognition,
    EducationalAccomplishment,
    BusinessImpact,
}
