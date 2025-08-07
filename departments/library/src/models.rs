use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct KnowledgeSource {
    pub id: Uuid,
    pub source_type: SourceType,
    pub title: String,
    pub url: Option<String>,
    pub content: Option<String>,
    pub summary: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ContentChunk {
    pub id: Uuid,
    pub source_id: Uuid,
    pub chunk_index: i32,
    pub content: String,
    pub content_type: ContentType,
    pub word_count: i32,
    pub embedding: Vec<f32>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "source_type", rename_all = "lowercase")]
pub enum SourceType {
    Book,
    Wikipedia,
    Website,
    News,
    Blog,
    Documentation,
    Research,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "content_type", rename_all = "lowercase")]
pub enum ContentType {
    Book,
    Wikipedia,
    WebContent,
    Documentation,
    Research,
    News,
    Blog,
    Chapter,
    Summary,
    KeyExcerpts,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub content: String,
    pub similarity: f32,
    pub source_title: String,
    pub chunk_index: i32,
    pub source_id: Uuid,
    pub chunk_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LibraryStats {
    pub total_sources: i64,
    pub sources_by_type: std::collections::HashMap<String, i64>,
    pub total_chunks: i64,
    pub total_content_size: i64,
}
