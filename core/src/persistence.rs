use async_trait::async_trait;
use anyhow::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    OrganizationalState, DepartmentState, ConversationArchive, 
    DepartmentMessage, Observation, DepartmentType,
    ConversationType, ArchiveSignificance
};

#[cfg(feature = "postgres")]
use sqlx::{PgPool, Row};

// Re-export for convenience
#[cfg(feature = "postgres")]
pub use sqlx;

#[cfg(feature = "postgres")]
pub async fn create_postgres_pool(database_url: &str) -> Result<PgPool> {
    PgPool::connect(database_url)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to connect to database: {}", e))
}

/// Repository trait for organizational state persistence
#[async_trait]
pub trait OrganizationalRepository: Send + Sync {
    async fn save_organizational_state(&self, org_id: Uuid, state: &OrganizationalState) -> Result<()>;
    async fn load_organizational_state(&self, org_id: Uuid) -> Result<Option<OrganizationalState>>;
    async fn save_conversation_archive(&self, org_id: Uuid, archive: &ConversationArchive) -> Result<()>;
    async fn load_conversation_archives(&self, org_id: Uuid) -> Result<Vec<ConversationArchive>>;
}

/// Repository trait for department state persistence  
#[async_trait]
pub trait DepartmentRepository: Send + Sync {
    async fn save_department_state(&self, state: &DepartmentState) -> Result<()>;
    async fn load_department_state(&self, dept_id: Uuid) -> Result<Option<DepartmentState>>;
    async fn save_observation(&self, observation: &Observation) -> Result<()>;
    async fn load_observations(&self, dept_id: Uuid, limit: Option<u32>) -> Result<Vec<Observation>>;
}

/// Repository trait for inter-department messaging
#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn save_message(&self, message: &DepartmentMessage) -> Result<()>;
    async fn get_message_history(&self, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>) -> Result<Vec<DepartmentMessage>>;
    async fn get_messages_by_department(&self, department: DepartmentType, limit: Option<u32>) -> Result<Vec<DepartmentMessage>>;
}

#[cfg(feature = "postgres")]
pub struct PostgresRepository {
    pool: PgPool,
}

#[cfg(feature = "postgres")]
impl PostgresRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn initialize_schema(&self) -> Result<()> {
        // Run the database migrations
        sqlx::migrate!("../infrastructure/database").run(&self.pool).await?;
        Ok(())
    }
}

#[cfg(feature = "postgres")]
#[async_trait]
impl OrganizationalRepository for PostgresRepository {
    async fn save_organizational_state(&self, org_id: Uuid, state: &OrganizationalState) -> Result<()> {
        // Convert Rust types to JSON for storage
        let performance_metrics_json = serde_json::to_value(&state.performance_metrics)?;
        let _context_json = serde_json::to_value(&state.context)?;
        let character_development_json = serde_json::to_value(&state.character_development)?;
        
        sqlx::query(
            r#"
            INSERT INTO organizations (
                id, mission_statement, creation_timestamp, current_phase,
                performance_metrics, character_development, financial_profile
            ) 
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (id) DO UPDATE SET
                mission_statement = EXCLUDED.mission_statement,
                current_phase = EXCLUDED.current_phase,
                performance_metrics = EXCLUDED.performance_metrics,
                character_development = EXCLUDED.character_development,
                updated_at = NOW()
            "#,
        )
        .bind(org_id)
        .bind(serde_json::to_string(&state.context.mission)?)
        .bind(state.context.creation_timestamp)
        .bind(serde_json::to_string(&state.context.current_phase)?)
        .bind(performance_metrics_json)
        .bind(character_development_json)
        .bind(serde_json::to_value(&state.context.financial_profile)?)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn load_organizational_state(&self, org_id: Uuid) -> Result<Option<OrganizationalState>> {
        let row = sqlx::query(
            "SELECT * FROM organizations WHERE id = $1"
        )
        .bind(org_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(_row) = row {
            // For now, return a default state since the exact mapping is complex
            // This can be improved incrementally
            Ok(Some(OrganizationalState::new()))
        } else {
            Ok(None)
        }
    }

    async fn save_conversation_archive(&self, org_id: Uuid, archive: &ConversationArchive) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO conversation_archives (
                id, organization_id, title, content, archived_at,
                conversation_type, significance
            ) 
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(archive.id)
        .bind(org_id)
        .bind(&archive.title)
        .bind(&archive.content)
        .bind(archive.archived_at)
        .bind(serde_json::to_string(&archive.conversation_type)?)
        .bind(serde_json::to_string(&archive.significance)?)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn load_conversation_archives(&self, org_id: Uuid) -> Result<Vec<ConversationArchive>> {
        let rows = sqlx::query(
            "SELECT * FROM conversation_archives WHERE organization_id = $1 ORDER BY archived_at DESC"
        )
        .bind(org_id)
        .fetch_all(&self.pool)
        .await?;

        let mut archives = Vec::new();
        for row in rows {
            let conversation_type: ConversationType = serde_json::from_str(&row.try_get::<String, _>("conversation_type")?)?;
            let significance: ArchiveSignificance = serde_json::from_str(&row.try_get::<String, _>("significance")?)?;

            archives.push(ConversationArchive {
                id: row.try_get("id")?,
                title: row.try_get("title")?,
                content: row.try_get("content")?,
                archived_at: row.try_get("archived_at")?,
                conversation_type,
                significance,
            });
        }

        Ok(archives)
    }
}

#[cfg(feature = "postgres")]
#[async_trait]
impl DepartmentRepository for PostgresRepository {
    async fn save_department_state(&self, state: &DepartmentState) -> Result<()> {
        let working_memory_json = serde_json::to_value(&state.working_memory)?;
        let performance_history_json = serde_json::to_value(&state.performance_history)?;
        let learning_data_json = serde_json::to_value(&state.learning_data)?;
        let _pending_actions_json = serde_json::to_value(&state.pending_actions)?;
        
        // For this simplified version, we'll use a generated UUID for department_id and organization_id
        let dept_id = uuid::Uuid::new_v4();
        let org_id = uuid::Uuid::new_v4();
        
        sqlx::query(
            r#"
            INSERT INTO department_states (
                department_id, organization_id, department_type, working_memory,
                active_agents, performance_history, learning_data
            ) 
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (department_id) DO UPDATE SET
                working_memory = EXCLUDED.working_memory,
                active_agents = EXCLUDED.active_agents,
                performance_history = EXCLUDED.performance_history,
                learning_data = EXCLUDED.learning_data,
                updated_at = NOW()
            "#,
        )
        .bind(dept_id)
        .bind(org_id)
        .bind(serde_json::to_string(&state.department_type)?)
        .bind(working_memory_json)
        .bind(&state.active_agents)
        .bind(performance_history_json)
        .bind(learning_data_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn load_department_state(&self, dept_id: Uuid) -> Result<Option<DepartmentState>> {
        let row = sqlx::query(
            "SELECT * FROM department_states WHERE department_id = $1"
        )
        .bind(dept_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let department_type: DepartmentType = serde_json::from_str(&row.try_get::<String, _>("department_type")?)?;
            
            Ok(Some(DepartmentState::new(department_type)))
        } else {
            Ok(None)
        }
    }

    async fn save_observation(&self, observation: &Observation) -> Result<()> {
        let data_json = serde_json::to_value(&observation.content)?;
        
        sqlx::query(
            r#"
            INSERT INTO observations (
                id, department_id, observation_type, data, confidence_score, recorded_at
            ) 
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(observation.id)
        .bind(observation.id) // Using observation.id as department_id for now
        .bind(serde_json::to_string(&observation.observation_type)?)
        .bind(data_json)
        .bind(observation.confidence)
        .bind(observation.timestamp)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn load_observations(&self, dept_id: Uuid, limit: Option<u32>) -> Result<Vec<Observation>> {
        let limit = limit.unwrap_or(100) as i64;
        
        let rows = sqlx::query(
            "SELECT * FROM observations WHERE department_id = $1 ORDER BY recorded_at DESC LIMIT $2"
        )
        .bind(dept_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        let mut observations = Vec::new();
        for row in rows {
            let observation_type = serde_json::from_str(&row.try_get::<String, _>("observation_type")?)?;
            let data = row.try_get::<serde_json::Value, _>("data")?;

            // Use Statistics as default department type
            let department = DepartmentType::Statistics;

            observations.push(Observation {
                id: row.try_get("id")?,
                department,
                observation_type,
                content: data.to_string(),
                context: serde_json::Value::Null,
                confidence: row.try_get("confidence_score")?,
                timestamp: row.try_get("recorded_at")?,
            });
        }

        Ok(observations)
    }
}

#[cfg(feature = "postgres")]
#[async_trait]
impl MessageRepository for PostgresRepository {
    async fn save_message(&self, message: &DepartmentMessage) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO department_messages (
                id, sender_department, recipient_department, message_type,
                content, sent_at
            ) 
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(message.id)
        .bind(serde_json::to_string(&message.from)?)
        .bind(serde_json::to_string(&message.to)?)
        .bind(serde_json::to_string(&message.message_type)?)
        .bind(serde_json::to_value(&message.content)?)
        .bind(message.timestamp)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_message_history(&self, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>>) -> Result<Vec<DepartmentMessage>> {
        let from = from.unwrap_or_else(|| Utc::now() - chrono::Duration::days(30));
        let to = to.unwrap_or_else(|| Utc::now());

        let rows = sqlx::query(
            "SELECT * FROM department_messages WHERE sent_at BETWEEN $1 AND $2 ORDER BY sent_at ASC"
        )
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await?;

        let mut messages = Vec::new();
        for row in rows {
            let sender = serde_json::from_str(&row.try_get::<String, _>("sender_department")?)?;
            let recipient = serde_json::from_str(&row.try_get::<String, _>("recipient_department")?)?;
            let message_type = serde_json::from_str(&row.try_get::<String, _>("message_type")?)?;
            let content = row.try_get::<serde_json::Value, _>("content")?;

            messages.push(DepartmentMessage {
                id: row.try_get("id")?,
                from: sender,
                to: recipient,
                message_type,
                content: serde_json::from_value(content)?,
                timestamp: row.try_get("sent_at")?,
                requires_response: false, // Default value
                correlation_id: None, // Default value
            });
        }

        Ok(messages)
    }

    async fn get_messages_by_department(&self, department: DepartmentType, limit: Option<u32>) -> Result<Vec<DepartmentMessage>> {
        let limit = limit.unwrap_or(50) as i64;
        let dept_str = serde_json::to_string(&department)?;

        let rows = sqlx::query(
            r#"
            SELECT * FROM department_messages 
            WHERE sender_department = $1 OR recipient_department = $1
            ORDER BY sent_at DESC 
            LIMIT $2
            "#,
        )
        .bind(dept_str)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        let mut messages = Vec::new();
        for row in rows {
            let sender = serde_json::from_str(&row.try_get::<String, _>("sender_department")?)?;
            let recipient = serde_json::from_str(&row.try_get::<String, _>("recipient_department")?)?;
            let message_type = serde_json::from_str(&row.try_get::<String, _>("message_type")?)?;
            let content = row.try_get::<serde_json::Value, _>("content")?;

            messages.push(DepartmentMessage {
                id: row.try_get("id")?,
                from: sender,
                to: recipient,
                message_type,
                content: serde_json::from_value(content)?,
                timestamp: row.try_get("sent_at")?,
                requires_response: false, // Default value
                correlation_id: None, // Default value
            });
        }

        Ok(messages)
    }
}
