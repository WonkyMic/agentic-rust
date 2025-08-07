use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use tokio::sync::mpsc;
use super::{DepartmentType, FinancialProfile};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentMessage {
    pub id: Uuid,
    pub from: DepartmentType,
    pub to: DepartmentType,
    pub message_type: MessageType,
    pub content: MessageContent,
    pub timestamp: DateTime<Utc>,
    pub requires_response: bool,
    pub correlation_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    Request,
    Response,
    Notification,
    Alert,
    Report,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageContent {
    FinancialAnalysisRequest {
        analysis_type: String,
        data: serde_json::Value,
    },
    FinancialReport {
        profile: FinancialProfile,
        recommendations: Vec<String>,
    },
    MilestoneAchieved {
        milestone_description: String,
        impact_assessment: String,
    },
    DecisionRequest {
        decision_description: String,
        options: Vec<String>,
        urgency: f32,
        importance: f32,
    },
    ArchiveRequest {
        content: String,
        significance: String,
    },
    Raw(serde_json::Value),
}

pub type MessageSender = mpsc::UnboundedSender<DepartmentMessage>;
pub type MessageReceiver = mpsc::UnboundedReceiver<DepartmentMessage>;

pub fn create_message_channel() -> (MessageSender, MessageReceiver) {
    mpsc::unbounded_channel()
}

impl DepartmentMessage {
    pub fn new_request(from: DepartmentType, to: DepartmentType, content: MessageContent) -> Self {
        Self {
            id: Uuid::new_v4(),
            from,
            to,
            message_type: MessageType::Request,
            content,
            timestamp: Utc::now(),
            requires_response: true,
            correlation_id: None,
        }
    }
    
    pub fn new_response(original: &DepartmentMessage, content: MessageContent) -> Self {
        Self {
            id: Uuid::new_v4(),
            from: original.to.clone(),
            to: original.from.clone(),
            message_type: MessageType::Response,
            content,
            timestamp: Utc::now(),
            requires_response: false,
            correlation_id: Some(original.id),
        }
    }

    pub fn new_notification(from: DepartmentType, to: DepartmentType, content: MessageContent) -> Self {
        Self {
            id: Uuid::new_v4(),
            from,
            to,
            message_type: MessageType::Notification,
            content,
            timestamp: Utc::now(),
            requires_response: false,
            correlation_id: None,
        }
    }
}
