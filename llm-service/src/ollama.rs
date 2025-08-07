use async_trait::async_trait;
use anyhow::{Result, Context};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{Duration, Instant};
use tracing::{debug, warn, info};

use crate::service::*;
use crate::context::ConversationContext;
use crate::config::LLMConfig;
use crate::metrics::LLMMetrics;
use crate::cache::{LLMCache, CacheKeyBuilder};
use agentic_core::DepartmentType;

/// Ollama LLM service implementation
#[derive(Debug)]
pub struct OllamaLLMService {
    client: Client,
    config: LLMConfig,
    metrics: LLMMetrics,
    cache: LLMCache,
    fallback_router: RuleBasedRouter,
}

/// Ollama API request structure
#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
    options: OllamaOptions,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    temperature: f32,
    num_predict: u32,
    top_p: f32,
    top_k: u32,
}

/// Ollama API response structure
#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
    #[allow(dead_code)]
    done: bool,
    #[serde(default)]
    eval_count: Option<u32>,
    #[serde(default)]
    #[allow(dead_code)]
    eval_duration: Option<u64>,
}

/// Model list response from Ollama
#[derive(Debug, Deserialize)]
struct ModelsResponse {
    models: Vec<ModelInfo>,
}

#[derive(Debug, Deserialize)]
struct ModelInfo {
    name: String,
    #[allow(dead_code)]
    size: u64,
    #[allow(dead_code)]
    digest: String,
    #[allow(dead_code)]
    details: ModelDetails,
}

#[derive(Debug, Deserialize)]
struct ModelDetails {
    #[serde(default)]
    #[allow(dead_code)]
    parameter_size: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    quantization_level: Option<String>,
}

impl OllamaLLMService {
    /// Create new Ollama service with configuration
    pub async fn new(config: LLMConfig) -> Result<Self> {
        config.validate().context("Invalid LLM configuration")?;
        
        let client = Client::builder()
            .timeout(config.request_timeout)
            .build()
            .context("Failed to create HTTP client")?;
        
        let service = Self {
            client,
            config: config.clone(),
            metrics: LLMMetrics::new(),
            cache: if config.cache_responses {
                LLMCache::new(1000, config.cache_ttl_hours)
            } else {
                LLMCache::new(1, 0) // Disabled cache
            },
            fallback_router: RuleBasedRouter::new(),
        };
        
        // Verify connection and ensure models are available
        service.verify_connection().await?;
        service.ensure_models_available().await?;
        
        info!("Ollama LLM service initialized successfully");
        Ok(service)
    }
    
    /// Verify connection to Ollama server
    async fn verify_connection(&self) -> Result<()> {
        let url = format!("{}/api/version", self.config.ollama_base_url);
        
        match self.client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                debug!("Ollama connection verified");
                Ok(())
            }
            Ok(response) => {
                anyhow::bail!("Ollama server error: {}", response.status())
            }
            Err(e) => {
                anyhow::bail!("Failed to connect to Ollama at {}: {}", self.config.ollama_base_url, e)
            }
        }
    }
    
    /// Ensure required models are available, pull if necessary
    async fn ensure_models_available(&self) -> Result<()> {
        let models = vec![
            &self.config.routing_model,
            &self.config.enhancement_model,
            &self.config.synthesis_model,
            &self.config.analysis_model,
        ];
        
        let available_models = self.list_available_models().await?;
        
        for model in models {
            if !self.is_model_available(model, &available_models) {
                info!("Model {} not found, attempting to pull...", model);
                self.pull_model(model).await?;
            } else {
                debug!("Model {} is available", model);
            }
        }
        
        Ok(())
    }
    
    /// List available models from Ollama
    async fn list_available_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.config.ollama_base_url);
        
        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch model list")?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch models: {}", response.status());
        }
        
        let models_response: ModelsResponse = response
            .json()
            .await
            .context("Failed to parse models response")?;
        
        Ok(models_response.models.into_iter().map(|m| m.name).collect())
    }
    
    /// Check if a model is available
    fn is_model_available(&self, model: &str, available_models: &[String]) -> bool {
        available_models.iter().any(|m| m.contains(model) || model.contains(m))
    }
    
    /// Pull a model from Ollama
    async fn pull_model(&self, model: &str) -> Result<()> {
        let url = format!("{}/api/pull", self.config.ollama_base_url);
        
        let request = json!({
            "name": model,
            "stream": false
        });
        
        info!("Pulling model {}... This may take several minutes", model);
        
        let response = self.client
            .post(&url)
            .json(&request)
            .timeout(Duration::from_secs(600)) // 10 minutes for model pull
            .send()
            .await
            .context("Failed to pull model")?;
        
        if response.status().is_success() {
            info!("Successfully pulled model {}", model);
            Ok(())
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Failed to pull model {}: {}", model, error_text)
        }
    }
    
    /// Query LLM with caching support
    async fn query_llm(&self, model: &str, prompt: &str) -> Result<String> {
        let start_time = Instant::now();
        
        // Check cache first
        if self.config.cache_responses {
            let cache_key = CacheKeyBuilder::new()
                .model(model)
                .prompt(prompt)
                .temperature(self.config.temperature)
                .build();
            
            if let Some(cached_response) = self.cache.get(cache_key) {
                self.metrics.record_cache_hit();
                debug!("Cache hit for model {} prompt hash {}", model, cache_key);
                return Ok(cached_response);
            }
            
            self.metrics.record_cache_miss();
        }
        
        // Make request to Ollama
        let url = format!("{}/api/generate", self.config.ollama_base_url);
        
        let request = OllamaRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
            options: OllamaOptions {
                temperature: self.config.temperature,
                num_predict: self.config.max_tokens,
                top_p: 0.9,
                top_k: 40,
            },
        };
        
        debug!("Querying Ollama with model {} for {} chars", model, prompt.len());
        
        let response = self.client
            .post(&url)
            .json(&request)
            .timeout(self.config.max_response_time)
            .send()
            .await
            .context("Failed to send request to Ollama")?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            anyhow::bail!("Ollama request failed: {}", error_text);
        }
        
        let ollama_response: OllamaResponse = response
            .json()
            .await
            .context("Failed to parse Ollama response")?;
        
        let response_time = start_time.elapsed();
        let tokens = ollama_response.eval_count.unwrap_or(0);
        
        // Record metrics
        self.metrics.record_success(
            LLMTask::Routing, // This will be overridden by specific task metrics
            model,
            response_time.as_millis() as u64,
            tokens,
        );
        
        // Cache response
        if self.config.cache_responses {
            let cache_key = CacheKeyBuilder::new()
                .model(model)
                .prompt(prompt)
                .temperature(self.config.temperature)
                .build();
            
            self.cache.put(
                cache_key,
                ollama_response.response.clone(),
                model.to_string(),
                tokens,
            );
        }
        
        debug!("LLM response received in {}ms, {} tokens", 
               response_time.as_millis(), tokens);
        
        Ok(ollama_response.response)
    }
    
    /// Build routing prompt for department selection
    fn build_routing_prompt(&self, input: &str, context: &ConversationContext) -> String {
        format!(
            r#"You are a smart router for an Agentic Organization system focused on FIRE (Financial Independence, Retire Early) planning. Route the user's request to the most appropriate department.

Available Departments:
- Statistics: Data analysis, metrics, financial calculations, performance tracking, budget analysis
- Archive: Knowledge management, documentation, conversation storage, note-taking
- Research: Learning, investigation, problem-solving, technical research, market analysis
- Operations: Task execution, process management, daily operations, action planning
- Product: Building, creating, developing solutions and tools, investment strategies
- Community: External engagement, family time, social optimization, networking

Current Context:
- User's Financial Goal: FIRE by age {} (currently {})
- Current Phase: {}
- Financial Status: {}
- Recent Conversations: {}

User Request: "{}"

Analyze this request and respond with ONLY the department name (Statistics, Archive, Research, Operations, Product, or Community).

Routing Guidelines:
- Numbers, calculations, analysis → Statistics
- Questions, learning, investigating → Research  
- Doing, implementing, executing → Operations
- Saving information, documenting → Archive
- Building, creating, planning → Product
- People, family, social → Community

If uncertain, choose Research for learning/analysis or Operations for execution."#,
            context.user_financial_profile.target_retirement_age,
            context.user_financial_profile.current_age,
            context.current_phase,
            context.get_financial_summary(),
            context.recent_topics.join(", "),
            input
        )
    }
    
    /// Build enhancement prompt for improving responses
    fn build_enhancement_prompt(&self, response: &str, context: &ConversationContext) -> String {
        let prefs = &context.user_preferences;
        
        format!(
            r#"Enhance this response for a FIRE planning context. Make it more helpful and personalized.

Original Response:
"{}"

User Context:
- Financial Goal: FIRE by age {} (currently {})
- Technical Level: {:?}
- Communication Style: {:?}
- Detail Level: {:?}
- Financial Status: {}

Enhancement Guidelines:
1. Connect advice to their FIRE goals when relevant
2. Match their preferred communication style
3. Include actionable steps if helpful
4. Use appropriate technical depth
5. Keep the core message but make it more engaging
6. Add context about how this fits their 7-year FIRE timeline

Provide the enhanced response:"#,
            response,
            context.user_financial_profile.target_retirement_age,
            context.user_financial_profile.current_age,
            prefs.technical_background,
            prefs.communication_tone,
            prefs.detail_level,
            context.get_financial_summary()
        )
    }
    
    /// Parse department from LLM response
    fn parse_department_response(&self, response: &str) -> Result<DepartmentType> {
        let response_lower = response.trim().to_lowercase();
        
        if response_lower.contains("statistics") {
            Ok(DepartmentType::Statistics)
        } else if response_lower.contains("archive") {
            Ok(DepartmentType::Archive)
        } else if response_lower.contains("research") {
            Ok(DepartmentType::Research)
        } else if response_lower.contains("operations") {
            Ok(DepartmentType::Operations)
        } else if response_lower.contains("product") {
            Ok(DepartmentType::Product)
        } else if response_lower.contains("community") {
            Ok(DepartmentType::Community)
        } else {
            // If unclear, default to Research for questions or Operations for actions
            if response_lower.contains("?") || response_lower.contains("how") || 
               response_lower.contains("what") || response_lower.contains("why") {
                Ok(DepartmentType::Research)
            } else {
                Ok(DepartmentType::Operations)
            }
        }
    }
    
    /// Get metrics for monitoring
    pub fn get_metrics(&self) -> &LLMMetrics {
        &self.metrics
    }
    
    /// Get cache statistics
    pub fn get_cache_stats(&self) -> crate::cache::CacheStatistics {
        self.cache.get_statistics()
    }
}

#[async_trait]
impl LLMService for OllamaLLMService {
    async fn route_request(&self, input: &str, context: &ConversationContext) -> Result<DepartmentType> {
        if !self.config.enabled {
            return self.fallback_router.route(input).await;
        }
        
        let model = &self.config.routing_model;
        let prompt = self.build_routing_prompt(input, context);
        
        match self.query_llm(model, &prompt).await {
            Ok(response) => {
                match self.parse_department_response(&response) {
                    Ok(department) => {
                        self.metrics.record_success(LLMTask::Routing, model, 0, 0);
                        debug!("LLM routed '{}' to {:?}", input, department);
                        Ok(department)
                    }
                    Err(e) => {
                        warn!("Failed to parse LLM routing response '{}': {}", response, e);
                        self.metrics.record_failure(LLMTask::Routing, model, "parse_error");
                        self.fallback_router.route(input).await
                    }
                }
            }
            Err(e) => {
                warn!("LLM routing failed: {}, falling back to rules", e);
                self.metrics.record_failure(LLMTask::Routing, model, "llm_error");
                self.fallback_router.route(input).await
            }
        }
    }
    
    async fn enhance_response(&self, department_response: &str, context: &ConversationContext) -> Result<String> {
        if !self.config.enabled || !self.config.enable_response_enhancement {
            return Ok(department_response.to_string());
        }
        
        let model = &self.config.enhancement_model;
        let prompt = self.build_enhancement_prompt(department_response, context);
        
        match self.query_llm(model, &prompt).await {
            Ok(enhanced) => {
                self.metrics.record_success(LLMTask::Enhancement, model, 0, 0);
                Ok(enhanced)
            }
            Err(e) => {
                warn!("Response enhancement failed: {}", e);
                self.metrics.record_failure(LLMTask::Enhancement, model, "enhancement_error");
                Ok(department_response.to_string())
            }
        }
    }
    
    async fn analyze_learning_opportunity(&self, _interaction: &UserInteraction) -> Result<LearningInsight> {
        if !self.config.enabled || !self.config.enable_learning_analysis {
            return Ok(LearningInsight {
                insight_type: InsightType::DataCollection,
                confidence: 0.5,
                recommendations: vec!["Enable LLM learning analysis for insights".to_string()],
                data_points_needed: vec![],
                priority: Priority::Low,
            });
        }
        
        // This is a simplified implementation
        // In production, this would analyze patterns across multiple interactions
        Ok(LearningInsight {
            insight_type: InsightType::UserPreference,
            confidence: 0.7,
            recommendations: vec![
                "Consider tracking user interaction patterns".to_string(),
                "Analyze response satisfaction scores".to_string(),
            ],
            data_points_needed: vec![
                "Response times".to_string(),
                "User feedback".to_string(),
            ],
            priority: Priority::Medium,
        })
    }
    
    async fn synthesize_knowledge(&self, query: &str, sources: &[KnowledgeSource], context: &ConversationContext) -> Result<String> {
        if !self.config.enabled || !self.config.enable_knowledge_synthesis {
            return Ok(format!("Knowledge synthesis disabled. Found {} relevant sources for: {}", sources.len(), query));
        }
        
        let model = &self.config.synthesis_model;
        
        let sources_text = sources.iter()
            .take(5) // Limit to top 5 sources
            .map(|s| format!("- {}: {}", s.title, s.summary))
            .collect::<Vec<_>>()
            .join("\n");
        
        let prompt = format!(
            r#"Synthesize knowledge to answer this query for a FIRE planning context.

Query: "{}"

Relevant Knowledge Sources:
{}

User Context: {}

Provide a comprehensive response that:
1. Directly answers the query
2. Connects to FIRE goals (retire by age {})
3. References the knowledge sources
4. Includes actionable next steps
5. Matches their {} technical level

Response:"#,
            query,
            sources_text,
            context.get_financial_summary(),
            context.user_financial_profile.target_retirement_age,
            format!("{:?}", context.user_preferences.technical_background)
        );
        
        match self.query_llm(model, &prompt).await {
            Ok(response) => {
                self.metrics.record_success(LLMTask::Synthesis, model, 0, 0);
                Ok(response)
            }
            Err(e) => {
                warn!("Knowledge synthesis failed: {}", e);
                self.metrics.record_failure(LLMTask::Synthesis, model, "synthesis_error");
                Ok(format!("Synthesis unavailable. Found {} relevant sources about: {}", sources.len(), query))
            }
        }
    }
    
    async fn health_check(&self) -> Result<ServiceHealth> {
        let start_time = Instant::now();
        
        match self.verify_connection().await {
            Ok(_) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                let available_models = self.list_available_models().await.unwrap_or_default();
                let model_info: Vec<crate::service::ModelInfo> = available_models.into_iter()
                    .map(|name| crate::service::ModelInfo {
                        name,
                        size_gb: 0.0, // Would need additional API call
                        is_loaded: true, // Assume loaded if listed
                        avg_response_time_ms: 1000, // Default estimate
                        parameters: 0, // Would need model details
                    })
                    .collect();
                
                let metrics = self.metrics.get_summary();
                
                Ok(ServiceHealth {
                    is_healthy: true,
                    available_models: model_info,
                    response_time_ms: response_time,
                    error_rate: 1.0 - metrics.success_rate,
                    last_check: chrono::Utc::now(),
                    issues: vec![],
                })
            }
            Err(e) => {
                Ok(ServiceHealth {
                    is_healthy: false,
                    available_models: vec![],
                    response_time_ms: 0,
                    error_rate: 1.0,
                    last_check: chrono::Utc::now(),
                    issues: vec![format!("Connection failed: {}", e)],
                })
            }
        }
    }
}

/// Rule-based fallback router for when LLM fails
#[derive(Debug)]
pub struct RuleBasedRouter;

impl RuleBasedRouter {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn route(&self, input: &str) -> Result<DepartmentType> {
        let input_lower = input.to_lowercase();
        
        // Enhanced keyword matching with FIRE context
        if input_lower.contains("analyze") || input_lower.contains("data") || 
           input_lower.contains("calculate") || input_lower.contains("metrics") ||
           input_lower.contains("budget") || input_lower.contains("expense") ||
           input_lower.contains("income") || input_lower.contains("portfolio") {
            Ok(DepartmentType::Statistics)
        } else if input_lower.contains("archive") || input_lower.contains("save") ||
                  input_lower.contains("store") || input_lower.contains("document") ||
                  input_lower.contains("remember") || input_lower.contains("note") {
            Ok(DepartmentType::Archive)
        } else if input_lower.contains("research") || input_lower.contains("learn") ||
                  input_lower.contains("investigate") || input_lower.contains("study") ||
                  input_lower.contains("how") || input_lower.contains("what") ||
                  input_lower.contains("why") || input_lower.contains("?") {
            Ok(DepartmentType::Research)
        } else if input_lower.contains("create") || input_lower.contains("build") ||
                  input_lower.contains("develop") || input_lower.contains("plan") ||
                  input_lower.contains("strategy") || input_lower.contains("design") {
            Ok(DepartmentType::Product)
        } else if input_lower.contains("family") || input_lower.contains("social") ||
                  input_lower.contains("community") || input_lower.contains("network") ||
                  input_lower.contains("relationship") {
            Ok(DepartmentType::Community)
        } else {
            // Default to Operations for action-oriented requests
            Ok(DepartmentType::Operations)
        }
    }
}
