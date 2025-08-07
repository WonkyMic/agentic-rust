use anyhow::Result;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

pub mod models;
pub mod storage;
pub mod embedding;
pub mod web_scraper;
pub mod content_processor;
pub mod config;

use models::*;
use storage::DatabaseManager;
use embedding::EmbeddingService;
use web_scraper::WebScraper;
use content_processor::ContentProcessor;
use config::ConfigManager;

#[derive(Debug)]
pub struct LibraryDepartment {
    pub db: DatabaseManager,
    pub embedding_service: EmbeddingService,
    pub web_scraper: WebScraper,
    pub content_processor: ContentProcessor,
}

impl LibraryDepartment {
    pub async fn new(database_url: &str) -> Result<Self> {
        let db = DatabaseManager::new(database_url).await?;
        let embedding_service = EmbeddingService::new().await?;
        let web_scraper = WebScraper::new();
        let content_processor = ContentProcessor::new();

        Ok(Self {
            db,
            embedding_service,
            web_scraper,
            content_processor,
        })
    }

    /// Create a new LibraryDepartment with automatic configuration loading
    pub async fn from_config() -> Result<Self> {
        let config_manager = ConfigManager::new();
        config_manager.init()?;
        
        let db_config = config_manager.load_database_config()?;
        let database_url = db_config.connection_string();
        
        Self::new(&database_url).await
    }

    /// Create a new LibraryDepartment for development
    pub async fn development() -> Result<Self> {
        let db_config = config::DatabaseConfig::development();
        let database_url = db_config.connection_string();
        
        Self::new(&database_url).await
    }

    /// Add a book to the library with metadata
    pub async fn add_book(&mut self, book_request: AddBookRequest) -> Result<KnowledgeSource> {
        let book_id = Uuid::new_v4();
        let knowledge_source = KnowledgeSource {
            id: book_id,
            source_type: SourceType::Book,
            title: book_request.title,
            url: None,
            content: None,
            summary: None,
            metadata: serde_json::json!({
                "author": book_request.author,
                "key_concepts": book_request.key_concepts,
                "decision_frameworks": book_request.decision_frameworks,
                "applicable_domains": book_request.applicable_domains,
                "strategic_insights": book_request.strategic_insights,
                "quotes": book_request.quotes
            }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        self.db.save_knowledge_source(&knowledge_source).await?;
        Ok(knowledge_source)
    }

    /// Add content to an existing knowledge source with vector embeddings
    pub async fn add_content(&mut self, source_id: Uuid, content: String, content_type: ContentType) -> Result<Vec<ContentChunk>> {
        // Process content into chunks
        let mut chunks = self.content_processor.chunk_content(source_id, &content, content_type)?;
        
        // Generate embeddings for each chunk
        for chunk in &mut chunks {
            let embedding = self.embedding_service.generate_embedding(&chunk.content).await?;
            chunk.embedding = embedding;
            
            // Save chunk to database
            self.db.save_content_chunk(chunk).await?;
        }

        Ok(chunks)
    }

    /// Fetch Wikipedia article and add to library
    pub async fn fetch_wikipedia(&mut self, title: &str) -> Result<(KnowledgeSource, Vec<ContentChunk>)> {
        let (source, content) = self.web_scraper.fetch_wikipedia(title).await?;
        self.db.save_knowledge_source(&source).await?;
        
        let chunks = self.add_content(source.id, content, ContentType::Wikipedia).await?;
        
        Ok((source, chunks))
    }

    /// Fetch web content and add to library
    pub async fn fetch_url(&mut self, url: &str) -> Result<(KnowledgeSource, Vec<ContentChunk>)> {
        let (source, content) = self.web_scraper.fetch_url(url).await?;
        self.db.save_knowledge_source(&source).await?;
        
        let chunks = self.add_content(source.id, content, ContentType::WebContent).await?;
        
        Ok((source, chunks))
    }

    /// Semantic search across all content
    pub async fn semantic_search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        let query_embedding = self.embedding_service.generate_embedding(query).await?;
        let results = self.db.vector_search(&query_embedding, limit).await?;
        Ok(results)
    }

    /// Get knowledge sources by type or topic
    pub async fn get_sources(&self, source_type: Option<SourceType>, topic: Option<&str>) -> Result<Vec<KnowledgeSource>> {
        self.db.get_knowledge_sources(source_type, topic).await
    }

    /// Get recommendations based on topic
    pub async fn get_recommendations(&self, topic: &str, limit: usize) -> Result<Vec<KnowledgeSource>> {
        let sources = self.db.get_knowledge_sources(None, Some(topic)).await?;
        Ok(sources.into_iter().take(limit).collect())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddBookRequest {
    pub title: String,
    pub author: String,
    pub key_concepts: Vec<String>,
    pub decision_frameworks: Vec<String>,
    pub applicable_domains: Vec<String>,
    pub strategic_insights: Vec<String>,
    pub quotes: Vec<String>,
}
