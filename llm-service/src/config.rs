use serde::{Deserialize, Serialize};
use std::time::Duration;
use anyhow::Result;

/// LLM service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    pub enabled: bool,
    pub ollama_base_url: String,
    pub routing_model: String,
    pub enhancement_model: String,
    pub synthesis_model: String,
    pub analysis_model: String,
    pub max_response_time: Duration,
    pub max_tokens: u32,
    pub temperature: f32,
    pub enable_response_enhancement: bool,
    pub enable_knowledge_synthesis: bool,
    pub enable_learning_analysis: bool,
    pub fallback_to_rules: bool,
    pub cache_responses: bool,
    pub cache_ttl_hours: u64,
    pub max_concurrent_requests: u32,
    pub retry_attempts: u32,
    pub request_timeout: Duration,
    
    // Cluster configuration
    pub cluster_config: Option<ClusterLLMConfig>,
}

/// Cluster-specific configuration for distributed deployment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterLLMConfig {
    pub deployment_mode: DeploymentMode,
    pub gpu_endpoints: Vec<GpuEndpoint>,
    pub cpu_fallback_endpoints: Vec<String>,
    pub cache_endpoints: Vec<CacheEndpoint>,
    pub network_config: NetworkConfig,
    pub model_routing: ModelRoutingStrategy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeploymentMode {
    Local,              // Single machine (current)
    Cluster,            // Distributed Pi cluster
    Hybrid,             // Pi cluster + GPU host
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuEndpoint {
    pub address: String,        // gpu-host.tailnet:11434
    pub capabilities: Vec<String>, // ["mixtral:8x7b", "llama2:13b"]
    pub max_concurrent: u32,    // 4-8 parallel requests
    pub priority: u8,           // 1 = highest priority
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEndpoint {
    pub address: String,        // pi1.tailnet:6379
    pub tier: CacheTier,        // L1, L2, L3
    pub ttl_seconds: u64,       // Cache lifetime
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CacheTier {
    L1Local,    // Pi local cache
    L2Cluster,  // Pi cluster shared cache  
    L3GPU,      // GPU host cache
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub tailscale_enabled: bool,
    pub connection_timeout_seconds: u64,
    pub retry_attempts: u32,
    pub health_check_interval_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModelRoutingStrategy {
    GPUFirst {
        gpu_timeout_seconds: u64,
        cpu_fallback: bool,
    },
    LoadBalanced {
        gpu_weight: f32,
        cpu_weight: f32,
    },
    Intelligent {
        complexity_threshold: f32,
        response_time_target_ms: u64,
    },
}

impl LLMConfig {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let cluster_config = Self::load_cluster_config()?;
        
        Ok(Self {
            enabled: env_var_bool("AGENTIC_LLM_ENABLED")?,
            ollama_base_url: env_var_string("OLLAMA_BASE_URL")
                .unwrap_or_else(|| "http://localhost:11434".to_string()),
            routing_model: env_var_string("AGENTIC_ROUTING_MODEL")
                .unwrap_or_else(|| "tinyllama:1.1b".to_string()),
            enhancement_model: env_var_string("AGENTIC_ENHANCEMENT_MODEL")
                .unwrap_or_else(|| "mistral:7b-instruct".to_string()),
            synthesis_model: env_var_string("AGENTIC_SYNTHESIS_MODEL")
                .unwrap_or_else(|| "mixtral:8x7b-instruct".to_string()),
            analysis_model: env_var_string("AGENTIC_ANALYSIS_MODEL")
                .unwrap_or_else(|| "mistral:7b-instruct".to_string()),
            max_response_time: Duration::from_secs(
                env_var_u64("AGENTIC_MAX_RESPONSE_TIME").unwrap_or(5)
            ),
            max_tokens: env_var_u32("AGENTIC_MAX_TOKENS").unwrap_or(1024),
            temperature: env_var_f32("AGENTIC_TEMPERATURE").unwrap_or(0.3),
            enable_response_enhancement: env_var_bool("AGENTIC_ENABLE_ENHANCEMENT")
                .unwrap_or(true),
            enable_knowledge_synthesis: env_var_bool("AGENTIC_ENABLE_SYNTHESIS")
                .unwrap_or(true),
            enable_learning_analysis: env_var_bool("AGENTIC_ENABLE_LEARNING")
                .unwrap_or(true),
            fallback_to_rules: env_var_bool("AGENTIC_FALLBACK_RULES")
                .unwrap_or(true),
            cache_responses: env_var_bool("AGENTIC_CACHE_RESPONSES")
                .unwrap_or(true),
            cache_ttl_hours: env_var_u64("AGENTIC_CACHE_TTL_HOURS").unwrap_or(1),
            max_concurrent_requests: env_var_u32("AGENTIC_MAX_CONCURRENT").unwrap_or(5),
            retry_attempts: env_var_u32("AGENTIC_RETRY_ATTEMPTS").unwrap_or(3),
            request_timeout: Duration::from_secs(
                env_var_u64("AGENTIC_REQUEST_TIMEOUT").unwrap_or(30)
            ),
            cluster_config,
        })
    }
    
    /// Load cluster configuration from environment variables
    fn load_cluster_config() -> Result<Option<ClusterLLMConfig>> {
        let deployment_mode = match env_var_string("AGENTIC_DEPLOYMENT_MODE").as_deref() {
            Some("cluster") => DeploymentMode::Cluster,
            Some("hybrid") => DeploymentMode::Hybrid,
            Some("local") | None => DeploymentMode::Local,
            Some(mode) => anyhow::bail!("Invalid deployment mode: {}", mode),
        };
        
        // Only create cluster config for cluster/hybrid modes
        if matches!(deployment_mode, DeploymentMode::Local) {
            return Ok(None);
        }
        
        let gpu_endpoints = Self::parse_gpu_endpoints()?;
        let cpu_fallback_endpoints = Self::parse_cpu_fallback_endpoints()?;
        let cache_endpoints = Self::parse_cache_endpoints()?;
        let network_config = Self::parse_network_config()?;
        let model_routing = Self::parse_model_routing_strategy()?;
        
        Ok(Some(ClusterLLMConfig {
            deployment_mode,
            gpu_endpoints,
            cpu_fallback_endpoints,
            cache_endpoints,
            network_config,
            model_routing,
        }))
    }
    
    fn parse_gpu_endpoints() -> Result<Vec<GpuEndpoint>> {
        let endpoints_str = env_var_string("AGENTIC_GPU_ENDPOINTS")
            .unwrap_or_else(|| "gpu-host.tailnet:11434".to_string());
        
        let mut endpoints = Vec::new();
        for endpoint_str in endpoints_str.split(',') {
            let parts: Vec<&str> = endpoint_str.trim().split(':').collect();
            if parts.len() >= 2 {
                let address = format!("{}:{}", parts[0], parts[1]);
                endpoints.push(GpuEndpoint {
                    address,
                    capabilities: vec![
                        "mixtral:8x7b-instruct".to_string(),
                        "mistral:7b-instruct".to_string(),
                        "llama2:13b-chat".to_string(),
                    ],
                    max_concurrent: env_var_u32("AGENTIC_GPU_MAX_CONCURRENT").unwrap_or(6),
                    priority: 1,
                });
            }
        }
        
        if endpoints.is_empty() {
            endpoints.push(GpuEndpoint {
                address: "gpu-host.tailnet:11434".to_string(),
                capabilities: vec!["mistral:7b-instruct".to_string()],
                max_concurrent: 4,
                priority: 1,
            });
        }
        
        Ok(endpoints)
    }
    
    fn parse_cpu_fallback_endpoints() -> Result<Vec<String>> {
        let endpoints_str = env_var_string("AGENTIC_CPU_FALLBACK_ENDPOINTS")
            .unwrap_or_else(|| "pi2.tailnet:8080,pi3.tailnet:8080".to_string());
        
        Ok(endpoints_str
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect())
    }
    
    fn parse_cache_endpoints() -> Result<Vec<CacheEndpoint>> {
        let mut endpoints = Vec::new();
        
        if let Some(l1_cache) = env_var_string("AGENTIC_CACHE_L1") {
            endpoints.push(CacheEndpoint {
                address: l1_cache,
                tier: CacheTier::L1Local,
                ttl_seconds: 3600, // 1 hour
            });
        }
        
        if let Some(l2_cache) = env_var_string("AGENTIC_CACHE_L2") {
            endpoints.push(CacheEndpoint {
                address: l2_cache,
                tier: CacheTier::L2Cluster,
                ttl_seconds: 7200, // 2 hours
            });
        }
        
        if let Some(l3_cache) = env_var_string("AGENTIC_CACHE_L3") {
            endpoints.push(CacheEndpoint {
                address: l3_cache,
                tier: CacheTier::L3GPU,
                ttl_seconds: 14400, // 4 hours
            });
        }
        
        Ok(endpoints)
    }
    
    fn parse_network_config() -> Result<NetworkConfig> {
        Ok(NetworkConfig {
            tailscale_enabled: env_var_bool("AGENTIC_TAILSCALE_ENABLED").unwrap_or(false),
            connection_timeout_seconds: env_var_u64("AGENTIC_CONNECTION_TIMEOUT").unwrap_or(10),
            retry_attempts: env_var_u32("AGENTIC_NETWORK_RETRY_ATTEMPTS").unwrap_or(3),
            health_check_interval_seconds: env_var_u64("AGENTIC_HEALTH_CHECK_INTERVAL").unwrap_or(30),
        })
    }
    
    fn parse_model_routing_strategy() -> Result<ModelRoutingStrategy> {
        let strategy = env_var_string("AGENTIC_MODEL_ROUTING_STRATEGY")
            .unwrap_or_else(|| "intelligent".to_string());
        
        match strategy.as_str() {
            "gpu_first" => Ok(ModelRoutingStrategy::GPUFirst {
                gpu_timeout_seconds: env_var_u64("AGENTIC_GPU_TIMEOUT").unwrap_or(10),
                cpu_fallback: env_var_bool("AGENTIC_CPU_FALLBACK").unwrap_or(true),
            }),
            "load_balanced" => Ok(ModelRoutingStrategy::LoadBalanced {
                gpu_weight: env_var_f32("AGENTIC_GPU_WEIGHT").unwrap_or(0.8),
                cpu_weight: env_var_f32("AGENTIC_CPU_WEIGHT").unwrap_or(0.2),
            }),
            "intelligent" | _ => Ok(ModelRoutingStrategy::Intelligent {
                complexity_threshold: env_var_f32("AGENTIC_COMPLEXITY_THRESHOLD").unwrap_or(0.7),
                response_time_target_ms: env_var_u64("AGENTIC_RESPONSE_TIME_TARGET").unwrap_or(2000),
            }),
        }
    }
    
    /// Validate configuration values
    pub fn validate(&self) -> Result<()> {
        if self.enabled && self.ollama_base_url.is_empty() {
            anyhow::bail!("Ollama base URL cannot be empty when LLM is enabled");
        }
        
        if self.temperature < 0.0 || self.temperature > 2.0 {
            anyhow::bail!("Temperature must be between 0.0 and 2.0");
        }
        
        if self.max_tokens == 0 {
            anyhow::bail!("Max tokens must be greater than 0");
        }
        
        if self.max_concurrent_requests == 0 {
            anyhow::bail!("Max concurrent requests must be greater than 0");
        }
        
        Ok(())
    }
    
    /// Get model name for specific task
    pub fn model_for_task(&self, task: &crate::service::LLMTask) -> &str {
        match task {
            crate::service::LLMTask::Routing => &self.routing_model,
            crate::service::LLMTask::Enhancement => &self.enhancement_model,
            crate::service::LLMTask::Synthesis => &self.synthesis_model,
            crate::service::LLMTask::Analysis => &self.analysis_model,
        }
    }
    
    /// Create optimized config for development
    pub fn development() -> Self {
        Self {
            enabled: true,
            ollama_base_url: "http://localhost:11434".to_string(),
            routing_model: "tinyllama:1.1b".to_string(),
            enhancement_model: "tinyllama:1.1b".to_string(), // Use smaller model for dev
            synthesis_model: "tinyllama:1.1b".to_string(),
            analysis_model: "tinyllama:1.1b".to_string(),
            max_response_time: Duration::from_secs(10), // More lenient for dev
            max_tokens: 512, // Smaller for faster responses
            temperature: 0.3,
            enable_response_enhancement: true,
            enable_knowledge_synthesis: false, // Disable for faster dev
            enable_learning_analysis: false,
            fallback_to_rules: true,
            cache_responses: true,
            cache_ttl_hours: 1,
            max_concurrent_requests: 2, // Lower for dev
            retry_attempts: 2,
            request_timeout: Duration::from_secs(15),
            cluster_config: None, // Local development mode
        }
    }
    
    /// Create production-optimized config
    pub fn production() -> Self {
        Self {
            enabled: true,
            ollama_base_url: "http://localhost:11434".to_string(),
            routing_model: "tinyllama:1.1b".to_string(),
            enhancement_model: "mistral:7b-instruct".to_string(),
            synthesis_model: "mixtral:8x7b-instruct".to_string(),
            analysis_model: "mistral:7b-instruct".to_string(),
            max_response_time: Duration::from_secs(5),
            max_tokens: 1024,
            temperature: 0.3,
            enable_response_enhancement: true,
            enable_knowledge_synthesis: true,
            enable_learning_analysis: true,
            fallback_to_rules: true,
            cache_responses: true,
            cache_ttl_hours: 4, // Longer cache for production
            max_concurrent_requests: 10,
            retry_attempts: 3,
            request_timeout: Duration::from_secs(30),
            cluster_config: None, // Can be configured for production cluster
        }
    }
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self::from_env().unwrap_or_else(|_| Self::development())
    }
}

// Helper functions for environment variable parsing
fn env_var_bool(key: &str) -> Result<bool> {
    match std::env::var(key) {
        Ok(val) => {
            match val.to_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Ok(true),
                "false" | "0" | "no" | "off" => Ok(false),
                _ => Err(anyhow::anyhow!("Invalid boolean value for {}: {}", key, val)),
            }
        }
        Err(std::env::VarError::NotPresent) => {
            // Default to false for most boolean flags except fallback
            Ok(key == "AGENTIC_FALLBACK_RULES")
        }
        Err(e) => Err(anyhow::anyhow!("Error reading {}: {}", key, e)),
    }
}

fn env_var_string(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

fn env_var_u64(key: &str) -> Option<u64> {
    std::env::var(key).ok()?.parse().ok()
}

fn env_var_u32(key: &str) -> Option<u32> {
    std::env::var(key).ok()?.parse().ok()
}

fn env_var_f32(key: &str) -> Option<f32> {
    std::env::var(key).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_validation() {
        let mut config = LLMConfig::development();
        assert!(config.validate().is_ok());
        
        config.temperature = -1.0;
        assert!(config.validate().is_err());
        
        config.temperature = 0.3;
        config.max_tokens = 0;
        assert!(config.validate().is_err());
    }
    
    #[test]
    fn test_model_selection() {
        let config = LLMConfig::production();
        
        assert_eq!(config.model_for_task(&crate::service::LLMTask::Routing), "tinyllama:1.1b");
        assert_eq!(config.model_for_task(&crate::service::LLMTask::Enhancement), "mistral:7b-instruct");
        assert_eq!(config.model_for_task(&crate::service::LLMTask::Synthesis), "mixtral:8x7b-instruct");
    }
}
