use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::VecDeque;

use agentic_core::{DepartmentType, FinancialProfile};

/// Conversation context for LLM operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationContext {
    pub session_id: Uuid,
    pub current_phase: String,
    pub recent_topics: Vec<String>,
    pub user_financial_profile: FinancialProfile,
    pub conversation_history: VecDeque<ContextMessage>,
    pub user_preferences: UserLearningPreferences,
    pub session_start: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
}

/// Message in conversation history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMessage {
    pub role: MessageRole,
    pub content: String,
    pub department: Option<DepartmentType>,
    pub timestamp: DateTime<Utc>,
    pub tokens_used: Option<u32>,
    pub response_time_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
    Department(DepartmentType),
}

/// User's learning preferences for AI customization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLearningPreferences {
    pub detail_level: DetailLevel,
    pub learning_style: LearningStyle,
    pub technical_background: TechnicalBackground,
    pub communication_tone: CommunicationTone,
    pub preferred_response_length: ResponseLength,
    pub include_examples: bool,
    pub include_actionable_steps: bool,
    pub financial_risk_tolerance: RiskTolerance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DetailLevel {
    Brief,        // Quick summaries
    Moderate,     // Balanced detail
    Comprehensive, // Full explanations
    Expert,       // Technical depth
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LearningStyle {
    Visual,         // Prefer charts, diagrams
    Analytical,     // Data-driven explanations
    Practical,      // Action-oriented
    Conversational, // Dialog-based learning
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TechnicalBackground {
    Beginner,     // New to financial concepts
    Intermediate, // Some experience
    Advanced,     // Experienced investor
    Expert,       // Professional level
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommunicationTone {
    Professional, // Formal, precise
    Casual,       // Friendly, informal
    Encouraging,  // Motivational, supportive
    Direct,       // Concise, to-the-point
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResponseLength {
    Short,   // 1-2 sentences
    Medium,  // 1-2 paragraphs
    Long,    // 3-5 paragraphs
    Detailed, // Comprehensive responses
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskTolerance {
    Conservative, // Low risk, steady growth
    Moderate,     // Balanced approach
    Aggressive,   // Higher risk for higher returns
    Variable,     // Depends on situation
}

impl ConversationContext {
    pub fn new(session_id: Uuid, financial_profile: FinancialProfile) -> Self {
        let now = Utc::now();
        Self {
            session_id,
            current_phase: "Learning".to_string(),
            recent_topics: Vec::new(),
            user_financial_profile: financial_profile,
            conversation_history: VecDeque::with_capacity(20),
            user_preferences: UserLearningPreferences::default(),
            session_start: now,
            last_activity: now,
        }
    }
    
    /// Add a message to conversation history (maintains max 20 messages)
    pub fn add_message(&mut self, message: ContextMessage) {
        if self.conversation_history.len() >= 20 {
            self.conversation_history.pop_front();
        }
        self.conversation_history.push_back(message);
        self.last_activity = Utc::now();
    }
    
    /// Get recent conversation summary for LLM context
    pub fn summarize_recent_activity(&self) -> String {
        self.conversation_history
            .iter()
            .rev()
            .take(5)
            .map(|msg| {
                let role_str = match &msg.role {
                    MessageRole::User => "User",
                    MessageRole::Assistant => "Assistant",
                    MessageRole::System => "System",
                    MessageRole::Department(dept) => match dept {
                        DepartmentType::Statistics => "Statistics",
                        DepartmentType::Archive => "Archive",
                        DepartmentType::Research => "Research",
                        DepartmentType::Operations => "Operations",
                        DepartmentType::Product => "Product",
                        DepartmentType::Community => "Community",
                    },
                };
                let content = if msg.content.len() > 100 {
                    format!("{}...", &msg.content[..97])
                } else {
                    msg.content.clone()
                };
                format!("{}: {}", role_str, content)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    
    /// Extract recent topics from conversation
    pub fn extract_recent_topics(&mut self) {
        // Simple keyword extraction from recent messages
        let recent_content: String = self.conversation_history
            .iter()
            .rev()
            .take(5)
            .filter(|msg| matches!(msg.role, MessageRole::User))
            .map(|msg| msg.content.clone())
            .collect::<Vec<_>>()
            .join(" ");
        
        // Basic topic extraction (could be enhanced with LLM)
        let mut topics = Vec::new();
        let content_lower = recent_content.to_lowercase();
        
        if content_lower.contains("fire") || content_lower.contains("retirement") {
            topics.push("FIRE Planning".to_string());
        }
        if content_lower.contains("invest") || content_lower.contains("portfolio") {
            topics.push("Investment Strategy".to_string());
        }
        if content_lower.contains("budget") || content_lower.contains("expense") {
            topics.push("Budgeting".to_string());
        }
        if content_lower.contains("tax") {
            topics.push("Tax Optimization".to_string());
        }
        if content_lower.contains("income") || content_lower.contains("salary") {
            topics.push("Income Growth".to_string());
        }
        
        self.recent_topics = topics;
    }
    
    /// Get financial context summary for LLM prompts
    pub fn get_financial_summary(&self) -> String {
        format!(
            "Age: {}, Target retirement: {}, Current assets: ${}, Liabilities: ${}, FIRE progress: {:.1}%",
            self.user_financial_profile.current_age,
            self.user_financial_profile.target_retirement_age,
            self.user_financial_profile.current_assets.amount,
            self.user_financial_profile.current_liabilities.amount,
            (self.user_financial_profile.current_assets.amount / self.user_financial_profile.fire_number.amount) * 100.0
        )
    }
    
    /// Check if session is still active (within 30 minutes of last activity)
    pub fn is_active(&self) -> bool {
        let now = Utc::now();
        now.signed_duration_since(self.last_activity).num_minutes() < 30
    }
    
    /// Get session duration
    pub fn session_duration(&self) -> chrono::Duration {
        self.last_activity.signed_duration_since(self.session_start)
    }
}

impl Default for UserLearningPreferences {
    fn default() -> Self {
        Self {
            detail_level: DetailLevel::Moderate,
            learning_style: LearningStyle::Practical,
            technical_background: TechnicalBackground::Intermediate,
            communication_tone: CommunicationTone::Encouraging,
            preferred_response_length: ResponseLength::Medium,
            include_examples: true,
            include_actionable_steps: true,
            financial_risk_tolerance: RiskTolerance::Moderate,
        }
    }
}

impl std::fmt::Display for MessageRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageRole::User => write!(f, "User"),
            MessageRole::Assistant => write!(f, "Assistant"),
            MessageRole::System => write!(f, "System"),
            MessageRole::Department(dept) => write!(f, "{:?}", dept),
        }
    }
}
