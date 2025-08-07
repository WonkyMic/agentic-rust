use async_trait::async_trait;
use anyhow::{Result, anyhow};
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use chrono::{DateTime, Utc};

use crate::{
    LLMService, LLMConfig, ClusterLLMConfig, ModelRoutingStrategy, 
    ConversationContext, ServiceHealth, UserInteraction, LearningInsight,
    KnowledgeSource
};
use agentic_core::DepartmentType;

/// Cluster-aware LLM service for distributed Pi + GPU deployment
pub struct ClusterLLMService {
    config: ClusterLLMConfig,
    gpu_clients: Vec<GpuClient>,
    cpu_clients: Vec<CpuClient>,
    multi_cache: Arc<RwLock<MultiTierCache>>,
    #[allow(dead_code)]
    health_monitor: Arc<RwLock<HealthMonitor>>,
    #[allow(dead_code)]
    load_balancer: LoadBalancer,
    #[allow(dead_code)]
    complexity_analyzer: ComplexityAnalyzer,
    metrics: Arc<RwLock<ClusterMetrics>>,
}

#[derive(Debug, Clone)]
pub struct GpuClient {
    pub endpoint: String,
    pub client: reqwest::Client,
    pub available_models: Vec<String>,
    pub max_concurrent: u32,
    pub current_load: Arc<RwLock<f32>>,
    pub priority: u8,
    pub last_health_check: Arc<RwLock<Option<DateTime<Utc>>>>,
    pub response_time_avg: Arc<RwLock<Duration>>,
}

#[derive(Debug, Clone)]
pub struct CpuClient {
    pub endpoint: String,
    pub client: reqwest::Client,
    pub capabilities: Vec<String>,
    pub response_time_avg: Arc<RwLock<Duration>>,
    pub current_load: Arc<RwLock<f32>>,
}

#[derive(Debug)]
pub struct MultiTierCache {
    l1_local: Option<crate::LLMCache>,
    l2_cluster: Option<RedisCache>,
    l3_gpu: Option<RedisCache>,
    cache_strategy: CacheStrategy,
}

#[derive(Debug, Clone)]
pub enum CacheStrategy {
    WriteThrough,   // Write to all tiers simultaneously
    WriteBack,      // Write to L1, async propagate
    ReadThrough,    // Check L1 -> L2 -> L3 -> Source
}

#[derive(Debug)]
pub struct RedisCache {
    #[allow(dead_code)]
    client: reqwest::Client,
    #[allow(dead_code)]
    endpoint: String,
}

#[derive(Debug)]
pub struct HealthMonitor {
    #[allow(dead_code)]
    gpu_health: HashMap<String, EndpointHealth>,
    #[allow(dead_code)]
    cpu_health: HashMap<String, EndpointHealth>,
    #[allow(dead_code)]
    last_check: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct EndpointHealth {
    pub is_healthy: bool,
    pub response_time: Duration,
    pub last_check: DateTime<Utc>,
    pub consecutive_failures: u32,
    pub error_rate: f32,
}

#[derive(Debug)]
pub struct LoadBalancer {
    #[allow(dead_code)]
    gpu_weights: HashMap<String, f32>,
    #[allow(dead_code)]
    cpu_weights: HashMap<String, f32>,
    #[allow(dead_code)]
    current_requests: HashMap<String, u32>,
}

#[derive(Debug)]
pub struct ComplexityAnalyzer {
    #[allow(dead_code)]
    complexity_cache: HashMap<String, f32>,
}

#[derive(Debug, Clone)]
pub struct ClusterMetrics {
    pub total_requests: u64,
    pub gpu_requests: u64,
    pub cpu_requests: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub average_response_time: Duration,
    pub gpu_utilization: f32,
    pub cpu_utilization: f32,
    pub failover_count: u64,
}

#[derive(Debug)]
pub enum EndpointType {
    GPU(GpuClient),
    CPU(CpuClient),
}

impl ClusterLLMService {
    pub async fn new(base_config: LLMConfig) -> Result<Self> {
        let cluster_config = base_config.cluster_config
            .ok_or_else(|| anyhow!("Cluster configuration required for ClusterLLMService"))?;
        
        let gpu_clients = Self::initialize_gpu_clients(&cluster_config).await?;
        let cpu_clients = Self::initialize_cpu_clients(&cluster_config).await?;
        let multi_cache = Arc::new(RwLock::new(
            Self::initialize_multi_cache(&cluster_config).await?
        ));
        
        let health_monitor = Arc::new(RwLock::new(HealthMonitor {
            gpu_health: HashMap::new(),
            cpu_health: HashMap::new(),
            last_check: Utc::now(),
        }));
        
        let load_balancer = LoadBalancer {
            gpu_weights: HashMap::new(),
            cpu_weights: HashMap::new(),
            current_requests: HashMap::new(),
        };
        
        let complexity_analyzer = ComplexityAnalyzer {
            complexity_cache: HashMap::new(),
        };
        
        let metrics = Arc::new(RwLock::new(ClusterMetrics {
            total_requests: 0,
            gpu_requests: 0,
            cpu_requests: 0,
            cache_hits: 0,
            cache_misses: 0,
            average_response_time: Duration::from_millis(0),
            gpu_utilization: 0.0,
            cpu_utilization: 0.0,
            failover_count: 0,
        }));
        
        Ok(Self {
            config: cluster_config,
            gpu_clients,
            cpu_clients,
            multi_cache,
            health_monitor,
            load_balancer,
            complexity_analyzer,
            metrics,
        })
    }
    
    async fn initialize_gpu_clients(config: &ClusterLLMConfig) -> Result<Vec<GpuClient>> {
        let mut clients = Vec::new();
        
        for endpoint in &config.gpu_endpoints {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(config.network_config.connection_timeout_seconds))
                .build()?;
            
            clients.push(GpuClient {
                endpoint: endpoint.address.clone(),
                client,
                available_models: endpoint.capabilities.clone(),
                max_concurrent: endpoint.max_concurrent,
                current_load: Arc::new(RwLock::new(0.0)),
                priority: endpoint.priority,
                last_health_check: Arc::new(RwLock::new(None)),
                response_time_avg: Arc::new(RwLock::new(Duration::from_millis(500))),
            });
        }
        
        Ok(clients)
    }
    
    async fn initialize_cpu_clients(config: &ClusterLLMConfig) -> Result<Vec<CpuClient>> {
        let mut clients = Vec::new();
        
        for endpoint in &config.cpu_fallback_endpoints {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(config.network_config.connection_timeout_seconds))
                .build()?;
            
            clients.push(CpuClient {
                endpoint: endpoint.clone(),
                client,
                capabilities: vec!["rule-based-routing".to_string()],
                response_time_avg: Arc::new(RwLock::new(Duration::from_millis(200))),
                current_load: Arc::new(RwLock::new(0.0)),
            });
        }
        
        Ok(clients)
    }
    
    async fn initialize_multi_cache(config: &ClusterLLMConfig) -> Result<MultiTierCache> {
        let mut l1_local = None;
        let mut l2_cluster = None;
        let mut l3_gpu = None;
        
        for cache_endpoint in &config.cache_endpoints {
            match cache_endpoint.tier {
                crate::CacheTier::L1Local => {
                    l1_local = Some(crate::LLMCache::new(1000, 1)); // 1000 entries, 1 hour TTL
                },
                crate::CacheTier::L2Cluster => {
                    l2_cluster = Some(RedisCache {
                        client: reqwest::Client::new(),
                        endpoint: cache_endpoint.address.clone(),
                    });
                },
                crate::CacheTier::L3GPU => {
                    l3_gpu = Some(RedisCache {
                        client: reqwest::Client::new(),
                        endpoint: cache_endpoint.address.clone(),
                    });
                },
            }
        }
        
        Ok(MultiTierCache {
            l1_local,
            l2_cluster,
            l3_gpu,
            cache_strategy: CacheStrategy::ReadThrough,
        })
    }
    
    async fn select_optimal_endpoint(&self, _task: ClusterLLMTask, complexity: f32) -> Result<EndpointType> {
        match &self.config.model_routing {
            ModelRoutingStrategy::GPUFirst { gpu_timeout_seconds, cpu_fallback } => {
                if let Ok(gpu_client) = self.get_available_gpu_client().await {
                    if self.gpu_health_check(&gpu_client, Duration::from_secs(*gpu_timeout_seconds)).await.is_ok() {
                        return Ok(EndpointType::GPU(gpu_client));
                    }
                }
                
                if *cpu_fallback {
                    let cpu_client = self.get_best_cpu_client().await?;
                    Ok(EndpointType::CPU(cpu_client))
                } else {
                    Err(anyhow!("GPU unavailable and CPU fallback disabled"))
                }
            },
            
            ModelRoutingStrategy::Intelligent { complexity_threshold, response_time_target_ms: _ } => {
                if complexity > *complexity_threshold {
                    // High complexity: prefer GPU
                    match self.get_available_gpu_client().await {
                        Ok(gpu_client) => Ok(EndpointType::GPU(gpu_client)),
                        Err(_) => {
                            let cpu_client = self.get_best_cpu_client().await?;
                            Ok(EndpointType::CPU(cpu_client))
                        }
                    }
                } else {
                    // Low complexity: prefer CPU for efficiency
                    match self.get_best_cpu_client().await {
                        Ok(cpu_client) => Ok(EndpointType::CPU(cpu_client)),
                        Err(_) => {
                            let gpu_client = self.get_available_gpu_client().await?;
                            Ok(EndpointType::GPU(gpu_client))
                        }
                    }
                }
            },
            
            ModelRoutingStrategy::LoadBalanced { gpu_weight, cpu_weight } => {
                let gpu_load = self.get_gpu_load().await;
                let cpu_load = self.get_cpu_load().await;
                
                let gpu_score = gpu_weight * (1.0 - gpu_load);
                let cpu_score = cpu_weight * (1.0 - cpu_load);
                
                if gpu_score > cpu_score {
                    match self.get_available_gpu_client().await {
                        Ok(gpu_client) => Ok(EndpointType::GPU(gpu_client)),
                        Err(_) => {
                            let cpu_client = self.get_best_cpu_client().await?;
                            Ok(EndpointType::CPU(cpu_client))
                        }
                    }
                } else {
                    match self.get_best_cpu_client().await {
                        Ok(cpu_client) => Ok(EndpointType::CPU(cpu_client)),
                        Err(_) => {
                            let gpu_client = self.get_available_gpu_client().await?;
                            Ok(EndpointType::GPU(gpu_client))
                        }
                    }
                }
            }
        }
    }
    
    async fn get_available_gpu_client(&self) -> Result<GpuClient> {
        let mut best_client = None;
        let mut best_score = f32::MIN;
        
        for client in &self.gpu_clients {
            let load = *client.current_load.read().await;
            let response_time = *client.response_time_avg.read().await;
            
            // Score based on load (lower is better) and priority (higher is better)
            let score = (client.priority as f32) * 10.0 - load * 5.0 - response_time.as_millis() as f32 / 100.0;
            
            if score > best_score && load < 0.8 { // Don't overload
                best_score = score;
                best_client = Some(client.clone());
            }
        }
        
        best_client.ok_or_else(|| anyhow!("No available GPU clients"))
    }
    
    async fn get_best_cpu_client(&self) -> Result<CpuClient> {
        if self.cpu_clients.is_empty() {
            return Err(anyhow!("No CPU clients available"));
        }
        
        // Return the client with lowest load
        let mut best_client = None;
        let mut best_load = f32::MAX;
        
        for client in &self.cpu_clients {
            let load = *client.current_load.read().await;
            if load < best_load {
                best_load = load;
                best_client = Some(client.clone());
            }
        }
        
        best_client.ok_or_else(|| anyhow!("No CPU clients available"))
    }
    
    async fn get_gpu_load(&self) -> f32 {
        if self.gpu_clients.is_empty() {
            return 1.0;
        }
        
        let total_load: f32 = {
            let mut sum = 0.0;
            for client in &self.gpu_clients {
                sum += *client.current_load.read().await;
            }
            sum
        };
        
        total_load / self.gpu_clients.len() as f32
    }
    
    async fn get_cpu_load(&self) -> f32 {
        if self.cpu_clients.is_empty() {
            return 1.0;
        }
        
        let total_load: f32 = {
            let mut sum = 0.0;
            for client in &self.cpu_clients {
                sum += *client.current_load.read().await;
            }
            sum
        };
        
        total_load / self.cpu_clients.len() as f32
    }
    
    async fn gpu_health_check(&self, client: &GpuClient, timeout: Duration) -> Result<()> {
        let url = format!("http://{}/api/tags", client.endpoint);
        let response = tokio::time::timeout(timeout, client.client.get(&url).send()).await??;
        
        if response.status().is_success() {
            *client.last_health_check.write().await = Some(Utc::now());
            Ok(())
        } else {
            Err(anyhow!("Health check failed with status: {}", response.status()))
        }
    }
    
    async fn analyze_complexity(&self, input: &str, context: &ConversationContext) -> Result<f32> {
        let mut complexity = 0.0;
        
        // Text length factor
        complexity += (input.len() as f32 / 1000.0).min(0.3);
        
        // Keywords indicating complexity
        let complex_keywords = ["analyze", "synthesize", "comprehensive", "detailed", "research"];
        for keyword in complex_keywords {
            if input.to_lowercase().contains(keyword) {
                complexity += 0.2;
            }
        }
        
        // Financial context complexity
        if input.contains("FIRE") || input.contains("investment") || input.contains("retirement") {
            complexity += 0.3;
        }
        
        // Conversation history factor
        if context.conversation_history.len() > 5 {
            complexity += 0.1;
        }
        
        Ok(complexity.min(1.0))
    }
}

#[derive(Debug, Clone)]
pub enum ClusterLLMTask {
    Routing,
    Enhancement,
    Synthesis,
    Analysis,
}

#[async_trait]
impl LLMService for ClusterLLMService {
    async fn route_request(&self, input: &str, context: &ConversationContext) -> Result<DepartmentType> {
        let start_time = Instant::now();
        let complexity = self.analyze_complexity(input, context).await?;
        
        // Try cache first
        let cache_key = format!("route:{}", input);
        let cache_key_hash = {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            let mut hasher = DefaultHasher::new();
            cache_key.hash(&mut hasher);
            hasher.finish()
        };
        
        {
            let mut cache_guard = self.multi_cache.write().await;
            if let Some(cached_result) = cache_guard.get(&cache_key_hash).await {
                if let Ok(department) = serde_json::from_str::<DepartmentType>(&cached_result) {
                    self.metrics.write().await.cache_hits += 1;
                    return Ok(department);
                }
            }
        }
        
        self.metrics.write().await.cache_misses += 1;
        
        // Select endpoint based on complexity
        let endpoint = self.select_optimal_endpoint(ClusterLLMTask::Routing, complexity).await?;
        
        let result = match endpoint {
            EndpointType::GPU(client) => {
                self.metrics.write().await.gpu_requests += 1;
                self.route_via_gpu(&client, input, context).await
            },
            EndpointType::CPU(client) => {
                self.metrics.write().await.cpu_requests += 1;
                self.route_via_cpu(&client, input, context).await
            },
        };
        
        // Update metrics
        let elapsed = start_time.elapsed();
        let mut metrics = self.metrics.write().await;
        metrics.total_requests += 1;
        metrics.average_response_time = 
            (metrics.average_response_time * (metrics.total_requests - 1) as u32 + elapsed) / metrics.total_requests as u32;
        
        // Cache successful result
        if let Ok(ref department) = result {
            if let Ok(serialized) = serde_json::to_string(department) {
                let mut cache_guard = self.multi_cache.write().await;
                cache_guard.put(cache_key_hash, serialized, "routing_model".to_string(), 100).await;
            }
        }
        
        result
    }
    
    async fn enhance_response(&self, response: &str, context: &ConversationContext) -> Result<String> {
        let complexity = self.analyze_complexity(response, context).await?;
        let endpoint = self.select_optimal_endpoint(ClusterLLMTask::Enhancement, complexity).await?;
        
        match endpoint {
            EndpointType::GPU(client) => {
                self.enhance_via_gpu(&client, response, context).await
            },
            EndpointType::CPU(_client) => {
                // CPU enhancement falls back to rule-based improvements
                Ok(format!("Enhanced: {}", response))
            },
        }
    }
    
    async fn analyze_learning_opportunity(&self, _interaction: &UserInteraction) -> Result<LearningInsight> {
        // Simple implementation for now
        Ok(LearningInsight {
            insight_type: crate::InsightType::UserPreference,
            confidence: 0.7,
            recommendations: vec!["Analyze cluster interactions for patterns".to_string()],
            data_points_needed: vec!["User interaction history".to_string()],
            priority: crate::Priority::Medium,
        })
    }
    
    async fn synthesize_knowledge(&self, _query: &str, _sources: &[KnowledgeSource], _context: &ConversationContext) -> Result<String> {
        // Implementation for knowledge synthesis
        Ok("Knowledge synthesized".to_string())
    }
    
    async fn health_check(&self) -> Result<ServiceHealth> {
        let mut healthy_gpus = 0;
        let total_gpus = self.gpu_clients.len();
        
        for client in &self.gpu_clients {
            if self.gpu_health_check(client, Duration::from_secs(5)).await.is_ok() {
                healthy_gpus += 1;
            }
        }
        
        let gpu_health_ratio = if total_gpus > 0 {
            healthy_gpus as f32 / total_gpus as f32
        } else {
            0.0
        };
        
        let cpu_available = !self.cpu_clients.is_empty();
        let is_healthy = gpu_health_ratio > 0.0 || cpu_available;
        
        Ok(ServiceHealth {
            is_healthy,
            response_time_ms: self.metrics.read().await.average_response_time.as_millis() as u64,
            available_models: if is_healthy { 
                vec![
                    crate::ModelInfo {
                        name: "mistral:7b-instruct".to_string(),
                        size_gb: 7.0,
                        is_loaded: true,
                        avg_response_time_ms: 1500,
                        parameters: 7_000_000_000,
                    },
                    crate::ModelInfo {
                        name: "tinyllama:1.1b".to_string(),
                        size_gb: 1.1,
                        is_loaded: true,
                        avg_response_time_ms: 800,
                        parameters: 1_100_000_000,
                    }
                ]
            } else { 
                Vec::new() 
            },
            last_check: Utc::now(),
            error_rate: if is_healthy { 0.0 } else { 1.0 },
            issues: if is_healthy { 
                Vec::new() 
            } else { 
                vec!["No healthy endpoints available".to_string()] 
            },
        })
    }
}

impl ClusterLLMService {
    async fn route_via_gpu(&self, client: &GpuClient, input: &str, context: &ConversationContext) -> Result<DepartmentType> {
        let prompt = self.build_routing_prompt(input, context);
        let response = self.query_gpu_model(client, &prompt, "mistral:7b-instruct").await?;
        self.parse_department_response(&response)
    }
    
    async fn route_via_cpu(&self, _client: &CpuClient, input: &str, _context: &ConversationContext) -> Result<DepartmentType> {
        // Fallback to rule-based routing
        self.rule_based_routing(input).await
    }
    
    async fn enhance_via_gpu(&self, client: &GpuClient, response: &str, context: &ConversationContext) -> Result<String> {
        let prompt = self.build_enhancement_prompt(response, context);
        self.query_gpu_model(client, &prompt, "mistral:7b-instruct").await
    }
    
    async fn query_gpu_model(&self, client: &GpuClient, prompt: &str, model: &str) -> Result<String> {
        let url = format!("http://{}/api/generate", client.endpoint);
        let request_body = serde_json::json!({
            "model": model,
            "prompt": prompt,
            "stream": false,
            "options": {
                "temperature": 0.3,
                "top_p": 0.9,
                "max_tokens": 1024
            }
        });
        
        let response = client.client
            .post(&url)
            .json(&request_body)
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(anyhow!("GPU model request failed: {}", response.status()));
        }
        
        let response_json: serde_json::Value = response.json().await?;
        response_json["response"]
            .as_str()
            .ok_or_else(|| anyhow!("Invalid response format"))
            .map(|s| s.to_string())
    }
    
    fn build_routing_prompt(&self, input: &str, context: &ConversationContext) -> String {
        let financial_summary = context.get_financial_summary();
        
        format!(
            r#"You are a smart router for an Agentic Organization system. Route the user's request to the most appropriate department.

Available Departments:
- Statistics: Data analysis, metrics, financial calculations, performance tracking
- Archive: Knowledge management, documentation, conversation storage
- Research: Learning, investigation, problem-solving, technical research
- Operations: Task execution, process management, daily operations

Current Context:
- User's Financial Profile: {}
- Session: {} messages in history

User Request: "{}"

Respond with ONLY the department name (Statistics, Archive, Research, or Operations).
If uncertain, choose Research for analysis or Operations for execution."#,
            financial_summary,
            context.conversation_history.len(),
            input
        )
    }
    
    fn build_enhancement_prompt(&self, response: &str, context: &ConversationContext) -> String {
        let financial_summary = context.get_financial_summary();
        
        format!(
            r#"Enhance this response to be more helpful and personalized for the user's FIRE journey.

Original Response: "{}"

User Context:
- Financial Profile: {}
- Learning Preferences: Detail level: {:?}, Style: {:?}

Provide an enhanced version that:
1. Adds specific, actionable advice
2. References the user's financial goals when relevant
3. Maintains the original intent but adds value
4. Uses the preferred communication style

Enhanced Response:"#,
            response,
            financial_summary,
            context.user_preferences.detail_level,
            context.user_preferences.learning_style
        )
    }
    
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
        } else {
            // Default fallback
            Ok(DepartmentType::Research)
        }
    }
    
    async fn rule_based_routing(&self, input: &str) -> Result<DepartmentType> {
        let input_lower = input.to_lowercase();
        
        if input_lower.contains("analyze") || input_lower.contains("data") || input_lower.contains("metrics") {
            Ok(DepartmentType::Statistics)
        } else if input_lower.contains("archive") || input_lower.contains("save") || input_lower.contains("store") {
            Ok(DepartmentType::Archive)
        } else if input_lower.contains("research") || input_lower.contains("learn") || input_lower.contains("investigate") {
            Ok(DepartmentType::Research)
        } else {
            Ok(DepartmentType::Operations)
        }
    }
}

impl MultiTierCache {
    pub async fn get(&mut self, key: &u64) -> Option<String> {
        // L1 Local cache check
        if let Some(l1) = &mut self.l1_local {
            if let Some(value) = l1.get(*key) {
                return Some(value);
            }
        }
        
        // L2 Cluster cache check (simplified - would need actual Redis implementation)
        if let Some(_l2) = &self.l2_cluster {
            // Redis implementation would go here
            // if let Ok(Some(value)) = l2.get(key).await { ... }
        }
        
        // L3 GPU cache check (simplified)
        if let Some(_l3) = &self.l3_gpu {
            // Redis implementation would go here
        }
        
        None
    }
    
    pub async fn put(&mut self, key: u64, value: String, model: String, tokens: u32) {
        match self.cache_strategy {
            CacheStrategy::WriteThrough => {
                // Write to all available tiers
                if let Some(l1) = &mut self.l1_local {
                    l1.put(key, value.clone(), model.clone(), tokens);
                }
                
                // Async write to remote caches would go here
            },
            
            CacheStrategy::WriteBack => {
                // Write to L1 immediately, propagate async
                if let Some(l1) = &mut self.l1_local {
                    l1.put(key, value, model, tokens);
                }
                
                // Async propagation would go here
            },
            
            CacheStrategy::ReadThrough => {
                // Only cache on read misses
                if let Some(l1) = &mut self.l1_local {
                    l1.put(key, value, model, tokens);
                }
            }
        }
    }
}
