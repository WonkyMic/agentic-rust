use anyhow::Result;
use reqwest::Client;
use scraper::{Html, Selector};
use serde_json::Value;
use uuid::Uuid;
use chrono::Utc;
use crate::models::{KnowledgeSource, SourceType};

#[derive(Debug)]
pub struct WebScraper {
    client: Client,
}

impl WebScraper {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn fetch_wikipedia(&self, title: &str) -> Result<(KnowledgeSource, String)> {
        let encoded_title = urlencoding::encode(title);
        let url = format!("https://en.wikipedia.org/api/rest_v1/page/summary/{}", encoded_title);
        
        let response = self.client
            .get(&url)
            .header("User-Agent", "Kaya-Library/1.0")
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Wikipedia API returned status: {}", response.status()));
        }
        
        let summary_data: Value = response.json().await?;
        
        let title = summary_data.get("title")
            .and_then(|t| t.as_str())
            .unwrap_or(title)
            .to_string();
        
        let extract = summary_data.get("extract")
            .and_then(|e| e.as_str())
            .unwrap_or("")
            .to_string();
        
        let wikipedia_url = summary_data.get("content_urls")
            .and_then(|urls| urls.get("desktop"))
            .and_then(|desktop| desktop.get("page"))
            .and_then(|page| page.as_str())
            .unwrap_or(&format!("https://en.wikipedia.org/wiki/{}", encoded_title))
            .to_string();
        
        let key_topics = self.extract_key_topics(&extract);
        
        let source = KnowledgeSource {
            id: Uuid::new_v4(),
            source_type: SourceType::Wikipedia,
            title,
            url: Some(wikipedia_url),
            content: None, // Content will be added separately
            summary: Some(extract.clone()),
            metadata: serde_json::json!({
                "key_topics": key_topics,
                "source": "wikipedia_api",
                "language": "en"
            }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        
        Ok((source, extract))
    }

    pub async fn fetch_url(&self, url: &str) -> Result<(KnowledgeSource, String)> {
        let response = self.client
            .get(url)
            .header("User-Agent", "Kaya-Library/1.0")
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(anyhow::anyhow!("HTTP error: {}", response.status()));
        }
        
        let html_content = response.text().await?;
        let document = Html::parse_document(&html_content);
        
        // Extract title
        let title_selector = Selector::parse("title").unwrap();
        let title = document.select(&title_selector)
            .next()
            .map(|element| element.inner_html())
            .unwrap_or_else(|| url.to_string());
        
        // Extract main content (try multiple selectors)
        let content_selectors = [
            "article", "main", ".content", "#content", 
            ".post-content", ".entry-content", "p"
        ];
        
        let mut content = String::new();
        for selector_str in &content_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    content.push_str(&element.text().collect::<Vec<_>>().join(" "));
                    content.push('\n');
                }
                if !content.trim().is_empty() {
                    break;
                }
            }
        }
        
        if content.trim().is_empty() {
            content = document.root_element().text().collect::<Vec<_>>().join(" ");
        }
        
        let source_type = self.classify_url(url);
        let key_topics = self.extract_key_topics(&content);
        
        let source = KnowledgeSource {
            id: Uuid::new_v4(),
            source_type,
            title,
            url: Some(url.to_string()),
            content: None, // Content will be added separately
            summary: None,
            metadata: serde_json::json!({
                "key_topics": key_topics,
                "source": "web_scraper",
                "content_length": content.len()
            }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        
        Ok((source, content))
    }

    fn classify_url(&self, url: &str) -> SourceType {
        if url.contains("wikipedia.org") {
            SourceType::Wikipedia
        } else if url.contains("news") || url.contains("bbc.") || url.contains("cnn.") {
            SourceType::News
        } else if url.contains("blog") || url.contains("medium.") {
            SourceType::Blog
        } else if url.contains("docs") || url.contains("documentation") {
            SourceType::Documentation
        } else if url.contains("arxiv") || url.contains("research") {
            SourceType::Research
        } else {
            SourceType::Website
        }
    }

    fn extract_key_topics(&self, content: &str) -> Vec<String> {
        // Simple keyword extraction - in production would use NLP
        let words: Vec<&str> = content.split_whitespace().collect();
        let mut topic_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        
        for word in words {
            let clean_word = word.to_lowercase()
                .trim_matches(|c: char| !c.is_alphabetic())
                .to_string();
            
            if clean_word.len() > 4 && !is_stop_word(&clean_word) {
                *topic_counts.entry(clean_word).or_insert(0) += 1;
            }
        }
        
        let mut topics: Vec<(String, usize)> = topic_counts.into_iter().collect();
        topics.sort_by(|a, b| b.1.cmp(&a.1));
        
        topics.into_iter()
            .take(5)
            .map(|(word, _)| word)
            .collect()
    }
}

fn is_stop_word(word: &str) -> bool {
    matches!(word, "the" | "and" | "or" | "but" | "in" | "on" | "at" | "to" | "for" | "of" | "with" | "by" | "from" | "about" | "into" | "through" | "during" | "before" | "after" | "above" | "below" | "between" | "among" | "this" | "that" | "these" | "those" | "a" | "an" | "is" | "are" | "was" | "were" | "be" | "been" | "being" | "have" | "has" | "had" | "do" | "does" | "did" | "will" | "would" | "could" | "should")
}
