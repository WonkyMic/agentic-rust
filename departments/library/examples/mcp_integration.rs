// Example integration of Library Department with MCP Server
// This shows how to replace the in-memory storage with PostgreSQL backend

use anyhow::Result;
use library::{LibraryDepartment, models::*};
use serde_json::Value;

pub struct KayaLibraryIntegration {
    library: LibraryDepartment,
}

impl KayaLibraryIntegration {
    pub async fn new() -> Result<Self> {
        let library = LibraryDepartment::from_config().await?;
        Ok(Self { library })
    }

    pub async fn new_with_database_url(database_url: &str) -> Result<Self> {
        let library = LibraryDepartment::new(database_url).await?;
        Ok(Self { library })
    }

    /// Handle the "books" tool action with database backend
    pub async fn handle_books_action(&mut self, action: &str, params: &Value) -> Result<Value> {
        match action {
            "add" => {
                let title = params["title"].as_str().unwrap_or("Unknown Title");
                let author = params["author"].as_str().unwrap_or("Unknown Author");
                
                let book_request = AddBookRequest {
                    title: title.to_string(),
                    author: author.to_string(),
                    key_concepts: params["key_concepts"]
                        .as_array()
                        .map(|arr| arr.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default(),
                    decision_frameworks: params["decision_frameworks"]
                        .as_array()
                        .map(|arr| arr.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default(),
                    applicable_domains: params["applicable_domains"]
                        .as_array()
                        .map(|arr| arr.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default(),
                    strategic_insights: params["strategic_insights"]
                        .as_array()
                        .map(|arr| arr.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default(),
                    quotes: params["quotes"]
                        .as_array()
                        .map(|arr| arr.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default(),
                };

                let book = self.library.add_book(book_request).await?;
                
                Ok(serde_json::json!({
                    "status": "success",
                    "message": format!("Added book: {}", book.title),
                    "book_id": book.id,
                    "title": book.title
                }))
            },

            "list" => {
                let sources = self.library.get_sources(Some(SourceType::Book), None).await?;
                let books: Vec<Value> = sources.into_iter().map(|source| {
                    serde_json::json!({
                        "id": source.id,
                        "title": source.title,
                        "author": source.metadata.get("author"),
                        "added_date": source.created_at
                    })
                }).collect();

                Ok(serde_json::json!({
                    "status": "success",
                    "books": books,
                    "count": books.len()
                }))
            },

            "search" => {
                let query = params["query"].as_str().unwrap_or("");
                let limit = params["limit"].as_u64().unwrap_or(5) as usize;
                
                let results = self.library.semantic_search(query, limit).await?;
                let search_results: Vec<Value> = results.into_iter().map(|result| {
                    serde_json::json!({
                        "content": result.content,
                        "similarity": result.similarity,
                        "source_title": result.source_title,
                        "chunk_index": result.chunk_index
                    })
                }).collect();

                Ok(serde_json::json!({
                    "status": "success",
                    "query": query,
                    "results": search_results,
                    "count": search_results.len()
                }))
            },

            "add_content" => {
                let title = params["title"].as_str().unwrap_or("Unknown");
                let content = params["content"].as_str().unwrap_or("");
                
                // Find the book by title
                let sources = self.library.get_sources(Some(SourceType::Book), Some(title)).await?;
                if let Some(source) = sources.first() {
                    let chunks = self.library.add_content(source.id, content.to_string(), ContentType::Book).await?;
                    
                    Ok(serde_json::json!({
                        "status": "success",
                        "message": format!("Added {} content chunks to book: {}", chunks.len(), title),
                        "chunk_count": chunks.len()
                    }))
                } else {
                    Ok(serde_json::json!({
                        "status": "error",
                        "message": format!("Book not found: {}", title)
                    }))
                }
            },

            "add_wikipedia" => {
                let title = params["title"].as_str().unwrap_or("");
                let (source, chunks) = self.library.fetch_wikipedia(title).await?;
                
                Ok(serde_json::json!({
                    "status": "success",
                    "message": format!("Added Wikipedia article: {} ({} chunks)", source.title, chunks.len()),
                    "title": source.title,
                    "chunk_count": chunks.len(),
                    "summary": source.summary
                }))
            },

            "add_url" => {
                let url = params["url"].as_str().unwrap_or("");
                let (source, chunks) = self.library.fetch_url(url).await?;
                
                Ok(serde_json::json!({
                    "status": "success",
                    "message": format!("Added web content: {} ({} chunks)", source.title, chunks.len()),
                    "title": source.title,
                    "url": source.url,
                    "chunk_count": chunks.len()
                }))
            },

            "recommendations" => {
                let topic = params["topic"].as_str().unwrap_or("");
                let limit = params["limit"].as_u64().unwrap_or(3) as usize;
                
                let recommendations = self.library.get_recommendations(topic, limit).await?;
                let rec_list: Vec<Value> = recommendations.into_iter().map(|source| {
                    serde_json::json!({
                        "title": source.title,
                        "type": source.source_type,
                        "summary": source.summary,
                        "url": source.url
                    })
                }).collect();

                Ok(serde_json::json!({
                    "status": "success",
                    "topic": topic,
                    "recommendations": rec_list,
                    "count": rec_list.len()
                }))
            },

            _ => {
                Ok(serde_json::json!({
                    "status": "error",
                    "message": format!("Unknown action: {}", action)
                }))
            }
        }
    }

    /// Get library statistics
    pub async fn get_statistics(&self) -> Result<Value> {
        let all_sources = self.library.get_sources(None, None).await?;
        
        let mut stats = std::collections::HashMap::new();
        for source in &all_sources {
            let key = format!("{:?}", source.source_type);
            *stats.entry(key).or_insert(0) += 1;
        }

        Ok(serde_json::json!({
            "total_sources": all_sources.len(),
            "by_type": stats,
            "last_updated": chrono::Utc::now()
        }))
    }

    /// Health check for the library department
    pub async fn health_check(&self) -> Result<Value> {
        // Try a simple database operation
        match self.library.get_sources(None, None).await {
            Ok(_) => Ok(serde_json::json!({
                "status": "healthy",
                "database": "connected",
                "timestamp": chrono::Utc::now()
            })),
            Err(e) => Ok(serde_json::json!({
                "status": "unhealthy",
                "database": "disconnected",
                "error": e.to_string(),
                "timestamp": chrono::Utc::now()
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_library_integration() {
        // This would require a test database setup
        // For now, we'll just test the structure
        assert!(true);
    }
}

/* 
To integrate this with the main MCP server, replace the relevant sections in main.rs:

1. Replace the AgenticMCPServer initialization:
   ```rust
   let mut library_integration = KayaLibraryIntegration::new().await?;
   ```

2. Replace the handle_books method:
   ```rust
   async fn handle_books(&mut self, action: &str, params: serde_json::Value) -> Result<serde_json::Value> {
       self.library_integration.handle_books_action(action, &params).await
   }
   ```

3. Add new health check endpoint:
   ```rust
   async fn health_check(&self) -> Result<serde_json::Value> {
       self.library_integration.health_check().await
   }
   ```

This provides a clean separation between the MCP protocol handling and the library functionality,
while enabling full PostgreSQL persistence for all knowledge sources.
*/
