use thiserror::Error;

#[derive(Error, Debug)]
pub enum AgenticError {
    #[error("Department not found: {0:?}")]
    DepartmentNotFound(super::DepartmentType),
    
    #[error("Agent not available for task: {0}")]
    AgentUnavailable(String),
    
    #[error("Invalid financial calculation: {0}")]
    FinancialCalculationError(String),
    
    #[error("State management error: {0}")]
    StateError(String),
    
    #[error("Message routing error: {0}")]
    MessageRoutingError(String),
    
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    #[error("Archive error: {0}")]
    ArchiveError(String),
    
    #[error("Transition not ready: {0}")]
    TransitionNotReady(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),
    
    #[error("Anyhow error: {0}")]
    Other(#[from] anyhow::Error),
}
