use anyhow::Result;
use sqlx::{PgPool, Row};
use uuid::Uuid;
use crate::models::*;

#[derive(Debug)]
pub struct DatabaseManager {
    pool: PgPool,
}

impl DatabaseManager {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url).await?;
        
        // Run migrations to ensure tables exist
        let manager = Self { pool };
        manager.run_migrations().await?;
        
        Ok(manager)
    }

    async fn run_migrations(&self) -> Result<()> {
        // Enable pgvector extension
        sqlx::query("CREATE EXTENSION IF NOT EXISTS vector")
            .execute(&self.pool)
            .await?;

        // Create enums
        sqlx::query(r#"
            DO $$ BEGIN
                CREATE TYPE source_type AS ENUM ('book', 'wikipedia', 'website', 'news', 'blog', 'documentation', 'research', 'other');
            EXCEPTION
                WHEN duplicate_object THEN null;
            END $$;
        "#)
        .execute(&self.pool)
        .await?;

        sqlx::query(r#"
            DO $$ BEGIN
                CREATE TYPE content_type AS ENUM ('book', 'wikipedia', 'webcontent', 'documentation', 'research', 'news', 'blog', 'chapter', 'summary', 'keyexcerpts');
            EXCEPTION
                WHEN duplicate_object THEN null;
            END $$;
        "#)
        .execute(&self.pool)
        .await?;

        // Create knowledge_sources table
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS knowledge_sources (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                source_type source_type NOT NULL,
                title TEXT NOT NULL,
                url TEXT,
                content TEXT,
                summary TEXT,
                metadata JSONB DEFAULT '{}',
                created_at TIMESTAMPTZ DEFAULT NOW(),
                updated_at TIMESTAMPTZ DEFAULT NOW()
            )
        "#)
        .execute(&self.pool)
        .await?;

        // Create content_chunks table with vector embeddings
        sqlx::query(r#"
            CREATE TABLE IF NOT EXISTS content_chunks (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                source_id UUID NOT NULL REFERENCES knowledge_sources(id) ON DELETE CASCADE,
                chunk_index INTEGER NOT NULL,
                content TEXT NOT NULL,
                content_type content_type NOT NULL,
                word_count INTEGER DEFAULT 0,
                embedding vector(384),
                metadata JSONB DEFAULT '{}',
                created_at TIMESTAMPTZ DEFAULT NOW(),
                updated_at TIMESTAMPTZ DEFAULT NOW()
            )
        "#)
        .execute(&self.pool)
        .await?;

        // Create indexes for performance
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_knowledge_sources_type ON knowledge_sources(source_type)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_knowledge_sources_created ON knowledge_sources(created_at)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_content_chunks_source ON content_chunks(source_id)")
            .execute(&self.pool)
            .await?;

        // Create vector similarity index for fast semantic search
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_content_chunks_embedding ON content_chunks USING ivfflat (embedding vector_cosine_ops) WITH (lists = 100)")
            .execute(&self.pool)
            .await
            .ok(); // This might fail if the index already exists

        Ok(())
    }

    pub async fn save_knowledge_source(&self, source: &KnowledgeSource) -> Result<KnowledgeSource> {
        let row = sqlx::query_as::<_, KnowledgeSource>(r#"
            INSERT INTO knowledge_sources (id, source_type, title, url, content, summary, metadata, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (id) DO UPDATE SET
                title = EXCLUDED.title,
                url = EXCLUDED.url,
                content = EXCLUDED.content,
                summary = EXCLUDED.summary,
                metadata = EXCLUDED.metadata,
                updated_at = NOW()
            RETURNING *
        "#)
        .bind(&source.id)
        .bind(&source.source_type)
        .bind(&source.title)
        .bind(&source.url)
        .bind(&source.content)
        .bind(&source.summary)
        .bind(&source.metadata)
        .bind(&source.created_at)
        .bind(&source.updated_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn save_content_chunk(&self, chunk: &ContentChunk) -> Result<ContentChunk> {
        let row = sqlx::query_as::<_, ContentChunk>(r#"
            INSERT INTO content_chunks (id, source_id, chunk_index, content, content_type, word_count, embedding, metadata, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
        "#)
        .bind(&chunk.id)
        .bind(&chunk.source_id)
        .bind(&chunk.chunk_index)
        .bind(&chunk.content)
        .bind(&chunk.content_type)
        .bind(&chunk.word_count)
        .bind(&chunk.embedding)
        .bind(&chunk.metadata)
        .bind(&chunk.created_at)
        .bind(&chunk.updated_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn get_knowledge_sources(&self, source_type: Option<SourceType>, topic: Option<&str>) -> Result<Vec<KnowledgeSource>> {
        let mut query = "SELECT * FROM knowledge_sources WHERE 1=1".to_string();
        let mut params: Vec<String> = Vec::new();

        if let Some(st) = source_type {
            params.push(format!("{:?}", st).to_lowercase());
            query.push_str(&format!(" AND source_type = ${}", params.len()));
        }

        if let Some(t) = topic {
            params.push(format!("%{}%", t));
            query.push_str(&format!(" AND (title ILIKE ${} OR metadata::text ILIKE ${})", params.len(), params.len()));
        }

        query.push_str(" ORDER BY created_at DESC");

        let mut sql_query = sqlx::query_as::<_, KnowledgeSource>(&query);
        
        for param in params {
            sql_query = sql_query.bind(param);
        }

        let sources = sql_query.fetch_all(&self.pool).await?;
        Ok(sources)
    }

    pub async fn vector_search(&self, query_embedding: &[f32], limit: usize) -> Result<Vec<SearchResult>> {
        let rows = sqlx::query(r#"
            SELECT 
                c.id as chunk_id,
                c.source_id,
                c.chunk_index,
                c.content,
                s.title as source_title,
                1 - (c.embedding <=> $1) as similarity
            FROM content_chunks c
            JOIN knowledge_sources s ON c.source_id = s.id
            ORDER BY c.embedding <=> $1
            LIMIT $2
        "#)
        .bind(query_embedding)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::new();
        
        for row in rows {
            let similarity = row.get::<f64, _>("similarity") as f32;

            results.push(SearchResult {
                content: row.get("content"),
                similarity,
                source_title: row.get("source_title"),
                chunk_index: row.get("chunk_index"),
                source_id: row.get("source_id"),
                chunk_id: row.get("chunk_id"),
            });
        }

        Ok(results)
    }

    pub async fn get_library_stats(&self) -> Result<LibraryStats> {
        let total_sources: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM knowledge_sources")
            .fetch_one(&self.pool)
            .await?;

        let total_chunks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM content_chunks")
            .fetch_one(&self.pool)
            .await?;

        let total_content_size: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(LENGTH(content)), 0) FROM content_chunks")
            .fetch_one(&self.pool)
            .await?;

        let type_rows = sqlx::query("SELECT source_type, COUNT(*) as count FROM knowledge_sources GROUP BY source_type")
            .fetch_all(&self.pool)
            .await?;

        let mut sources_by_type = std::collections::HashMap::new();
        for row in type_rows {
            let source_type: String = row.get("source_type");
            let count: i64 = row.get("count");
            sources_by_type.insert(source_type, count);
        }

        Ok(LibraryStats {
            total_sources,
            sources_by_type,
            total_chunks,
            total_content_size,
        })
    }
}
