pub mod types;
pub mod traits;
pub mod state;
pub mod decision;
pub mod errors;
pub mod messaging;
pub mod persistence;
pub mod config;
pub mod private_config;

// Re-export specific items to avoid ambiguity
pub use types::{
    organizational::*, financial::*, character::*, research::*,
};
pub use traits::{
    agent::*, department::*,
};
pub use state::{
    hierarchical::*, 
    organizational::*,
};
pub use decision::{
    eisenhower::*, fire_foo::*,
};
pub use errors::*;
pub use messaging::{
    // Re-export messaging items with clear names
    DepartmentMessage, MessageType, MessageContent, 
    MessageSender, MessageReceiver, create_message_channel,
};

pub use persistence::{
    OrganizationalRepository, DepartmentRepository, MessageRepository,
};

pub use config::{
    SecretsConfig, DatabaseConfig, ApplicationConfig, McpConfig, ClusterConfig, SecurityConfig,
};

pub use private_config::{
    PrivateConfig, OrganizationalPrivateConfig, PersonasConfig, KayaPersonaConfig,
    MissionStatement, FireGoals, CareerObjectives, CommunityImpact,
};

#[cfg(feature = "postgres")]
pub use persistence::{
    PostgresRepository, create_postgres_pool,
};