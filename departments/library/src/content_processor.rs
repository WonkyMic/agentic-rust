use anyhow::Result;
use uuid::Uuid;
use chrono::Utc;
use crate::models::{ContentChunk, ContentType};

#[derive(Debug)]
pub struct ContentProcessor {
    chunk_size: usize,
    overlap_size: usize,
}

impl ContentProcessor {
    pub fn new() -> Self {
        Self {
            chunk_size: 1000,  // Default chunk size
            overlap_size: 100, // Default overlap
        }
    }

    pub fn with_chunk_size(mut self, size: usize) -> Self {
        self.chunk_size = size;
        self
    }

    pub fn with_overlap(mut self, overlap: usize) -> Self {
        self.overlap_size = overlap;
        self
    }

    pub fn chunk_content(
        &self,
        source_id: Uuid,
        content: &str,
        content_type: ContentType,
    ) -> Result<Vec<ContentChunk>> {
        match content_type {
            ContentType::Book => self.chunk_book_content(source_id, content),
            ContentType::Wikipedia => self.chunk_wikipedia_content(source_id, content),
            ContentType::WebContent => self.chunk_web_content(source_id, content),
            ContentType::Documentation => self.chunk_documentation_content(source_id, content),
            ContentType::Research => self.chunk_research_content(source_id, content),
            ContentType::News => self.chunk_news_content(source_id, content),
            ContentType::Blog => self.chunk_blog_content(source_id, content),
            ContentType::Chapter => self.chunk_book_content(source_id, content), // Treat like book content
            ContentType::Summary => self.chunk_web_content(source_id, content), // Treat like web content
            ContentType::KeyExcerpts => self.chunk_web_content(source_id, content), // Treat like web content
        }
    }

    fn chunk_book_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // Book-specific chunking: prefer paragraph breaks and chapters
        let chunks = self.smart_chunk_by_paragraphs(content);
        self.create_chunks(source_id, chunks, ContentType::Book)
    }

    fn chunk_wikipedia_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // Wikipedia articles are usually well-structured with clear sections
        let chunks = self.smart_chunk_by_sentences(content);
        self.create_chunks(source_id, chunks, ContentType::Wikipedia)
    }

    fn chunk_web_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // General web content - use mixed approach
        let chunks = self.smart_chunk_by_paragraphs(content);
        self.create_chunks(source_id, chunks, ContentType::WebContent)
    }

    fn chunk_documentation_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // Documentation often has code blocks and examples
        let chunks = self.chunk_with_code_awareness(content);
        self.create_chunks(source_id, chunks, ContentType::Documentation)
    }

    fn chunk_research_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // Research papers have abstracts, sections, references
        let chunks = self.smart_chunk_by_sentences(content);
        self.create_chunks(source_id, chunks, ContentType::Research)
    }

    fn chunk_news_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // News articles are typically shorter and paragraph-based
        let chunks = self.smart_chunk_by_paragraphs(content);
        self.create_chunks(source_id, chunks, ContentType::News)
    }

    fn chunk_blog_content(&self, source_id: Uuid, content: &str) -> Result<Vec<ContentChunk>> {
        // Blog posts vary widely - use flexible approach
        let chunks = self.smart_chunk_by_paragraphs(content);
        self.create_chunks(source_id, chunks, ContentType::Blog)
    }

    fn smart_chunk_by_paragraphs(&self, content: &str) -> Vec<String> {
        let paragraphs: Vec<&str> = content.split("\n\n").collect();
        let mut chunks = Vec::new();
        let mut current_chunk = String::new();

        for paragraph in paragraphs {
            let paragraph = paragraph.trim();
            if paragraph.is_empty() {
                continue;
            }

            // Check if adding this paragraph would exceed chunk size
            if !current_chunk.is_empty() && 
               current_chunk.len() + paragraph.len() + 2 > self.chunk_size {
                // Save current chunk and start new one with overlap
                chunks.push(current_chunk.clone());
                
                // Create overlap from end of current chunk
                current_chunk = self.create_overlap(&current_chunk) + "\n\n" + paragraph;
            } else {
                // Add paragraph to current chunk
                if !current_chunk.is_empty() {
                    current_chunk.push_str("\n\n");
                }
                current_chunk.push_str(paragraph);
            }
        }

        // Add final chunk if it has content
        if !current_chunk.trim().is_empty() {
            chunks.push(current_chunk);
        }

        // If no paragraphs were found, fall back to sentence-based chunking
        if chunks.is_empty() {
            return self.smart_chunk_by_sentences(content);
        }

        chunks
    }

    fn smart_chunk_by_sentences(&self, content: &str) -> Vec<String> {
        let sentences: Vec<&str> = content
            .split(|c| c == '.' || c == '!' || c == '?')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        let mut chunks = Vec::new();
        let mut current_chunk = String::new();

        for sentence in sentences {
            let sentence_with_period = format!("{}. ", sentence);
            
            if !current_chunk.is_empty() && 
               current_chunk.len() + sentence_with_period.len() > self.chunk_size {
                chunks.push(current_chunk.trim().to_string());
                current_chunk = self.create_overlap(&current_chunk) + &sentence_with_period;
            } else {
                current_chunk.push_str(&sentence_with_period);
            }
        }

        if !current_chunk.trim().is_empty() {
            chunks.push(current_chunk.trim().to_string());
        }

        // If no sentences were found, fall back to character-based chunking
        if chunks.is_empty() {
            return self.character_based_chunk(content);
        }

        chunks
    }

    fn chunk_with_code_awareness(&self, content: &str) -> Vec<String> {
        // Simple code block detection - look for triple backticks or indented blocks
        let lines: Vec<&str> = content.lines().collect();
        let mut chunks = Vec::new();
        let mut current_chunk = String::new();
        let mut in_code_block = false;

        for line in lines {
            let line_with_newline = format!("{}\n", line);
            
            // Detect code block boundaries
            if line.trim().starts_with("```") {
                in_code_block = !in_code_block;
            }

            // If we're in a code block, don't split
            if in_code_block {
                current_chunk.push_str(&line_with_newline);
                continue;
            }

            // Check if adding this line would exceed chunk size
            if !current_chunk.is_empty() && 
               current_chunk.len() + line_with_newline.len() > self.chunk_size {
                chunks.push(current_chunk.trim().to_string());
                current_chunk = self.create_overlap(&current_chunk) + &line_with_newline;
            } else {
                current_chunk.push_str(&line_with_newline);
            }
        }

        if !current_chunk.trim().is_empty() {
            chunks.push(current_chunk.trim().to_string());
        }

        chunks
    }

    fn character_based_chunk(&self, content: &str) -> Vec<String> {
        let mut chunks = Vec::new();
        let mut start = 0;

        while start < content.len() {
            let end = std::cmp::min(start + self.chunk_size, content.len());
            let chunk = &content[start..end];
            chunks.push(chunk.to_string());
            
            // Move start position with overlap
            start += self.chunk_size - self.overlap_size;
        }

        chunks
    }

    fn create_overlap(&self, chunk: &str) -> String {
        if chunk.len() <= self.overlap_size {
            return chunk.to_string();
        }

        let start_pos = chunk.len() - self.overlap_size;
        
        // Try to find a natural break point (sentence or paragraph)
        if let Some(last_sentence) = chunk[start_pos..].find(". ") {
            chunk[start_pos + last_sentence + 2..].to_string()
        } else if let Some(last_paragraph) = chunk[start_pos..].find("\n\n") {
            chunk[start_pos + last_paragraph + 2..].to_string()
        } else {
            chunk[start_pos..].to_string()
        }
    }

    fn create_chunks(
        &self,
        source_id: Uuid,
        chunk_texts: Vec<String>,
        content_type: ContentType,
    ) -> Result<Vec<ContentChunk>> {
        let mut chunks = Vec::new();
        let now = Utc::now();

        for (index, text) in chunk_texts.into_iter().enumerate() {
            if text.trim().is_empty() {
                continue; // Skip empty chunks
            }

            let chunk = ContentChunk {
                id: Uuid::new_v4(),
                source_id,
                chunk_index: index as i32,
                content: text.clone(),
                content_type: content_type.clone(),
                word_count: self.count_words(&text),
                embedding: vec![], // Will be populated by embedding service
                metadata: serde_json::json!({
                    "processor_version": "1.0",
                    "chunk_method": self.get_chunk_method(&content_type),
                    "original_length": text.len()
                }),
                created_at: now,
                updated_at: now,
            };
            chunks.push(chunk);
        }

        Ok(chunks)
    }

    fn count_words(&self, text: &str) -> i32 {
        text.split_whitespace().count() as i32
    }

    fn get_chunk_method(&self, content_type: &ContentType) -> &'static str {
        match content_type {
            ContentType::Book => "paragraph_aware",
            ContentType::Wikipedia => "sentence_aware",
            ContentType::WebContent => "paragraph_aware",
            ContentType::Documentation => "code_aware",
            ContentType::Research => "sentence_aware",
            ContentType::News => "paragraph_aware",
            ContentType::Blog => "paragraph_aware",
            ContentType::Chapter => "paragraph_aware",
            ContentType::Summary => "sentence_aware",
            ContentType::KeyExcerpts => "sentence_aware",
        }
    }
}

impl Default for ContentProcessor {
    fn default() -> Self {
        Self::new()
    }
}
