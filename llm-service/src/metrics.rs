use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use chrono::{DateTime, Utc, Duration};
use serde::{Deserialize, Serialize};

use crate::service::LLMTask;

/// Thread-safe metrics collection for LLM operations
#[derive(Debug, Clone)]
pub struct LLMMetrics {
    data: Arc<RwLock<MetricsData>>,
}

#[derive(Debug, Default)]
struct MetricsData {
    request_counts: HashMap<LLMTask, u64>,
    success_counts: HashMap<LLMTask, u64>,
    failure_counts: HashMap<LLMTask, u64>,
    response_times: HashMap<LLMTask, Vec<u64>>, // milliseconds
    token_usage: HashMap<LLMTask, Vec<u32>>,
    cache_hits: u64,
    cache_misses: u64,
    model_stats: HashMap<String, ModelStats>,
    errors: Vec<ErrorRecord>,
    start_time: DateTime<Utc>,
}

#[derive(Debug, Clone)]
struct ModelStats {
    request_count: u64,
    total_response_time: u64,
    total_tokens: u64,
    error_count: u64,
}

#[derive(Debug, Clone)]
struct ErrorRecord {
    task: LLMTask,
    model: String,
    error_type: String,
    timestamp: DateTime<Utc>,
}

/// Summary of metrics for reporting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSummary {
    pub total_requests: u64,
    pub total_successes: u64,
    pub total_failures: u64,
    pub success_rate: f32,
    pub avg_response_time_ms: f32,
    pub cache_hit_rate: f32,
    pub task_breakdown: HashMap<String, TaskMetrics>,
    pub model_performance: HashMap<String, ModelPerformance>,
    pub uptime_hours: f32,
    pub errors_last_hour: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMetrics {
    pub request_count: u64,
    pub success_rate: f32,
    pub avg_response_time_ms: f32,
    pub avg_tokens: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPerformance {
    pub request_count: u64,
    pub avg_response_time_ms: f32,
    pub tokens_per_second: f32,
    pub error_rate: f32,
}

impl LLMMetrics {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(MetricsData {
                start_time: Utc::now(),
                ..Default::default()
            })),
        }
    }
    
    /// Record a successful LLM request
    pub fn record_success(&self, task: LLMTask, model: &str, response_time_ms: u64, tokens: u32) {
        let mut data = self.data.write();
        
        // Update request counts
        *data.request_counts.entry(task.clone()).or_insert(0) += 1;
        *data.success_counts.entry(task.clone()).or_insert(0) += 1;
        
        // Record response time
        data.response_times.entry(task.clone()).or_insert_with(Vec::new).push(response_time_ms);
        
        // Record token usage
        data.token_usage.entry(task.clone()).or_insert_with(Vec::new).push(tokens);
        
        // Update model stats
        let model_stats = data.model_stats.entry(model.to_string()).or_insert_with(|| ModelStats {
            request_count: 0,
            total_response_time: 0,
            total_tokens: 0,
            error_count: 0,
        });
        model_stats.request_count += 1;
        model_stats.total_response_time += response_time_ms;
        model_stats.total_tokens += tokens as u64;
    }
    
    /// Record a failed LLM request
    pub fn record_failure(&self, task: LLMTask, model: &str, error_type: &str) {
        let mut data = self.data.write();
        
        // Update counts
        *data.request_counts.entry(task.clone()).or_insert(0) += 1;
        *data.failure_counts.entry(task.clone()).or_insert(0) += 1;
        
        // Update model error count
        let model_stats = data.model_stats.entry(model.to_string()).or_insert_with(|| ModelStats {
            request_count: 0,
            total_response_time: 0,
            total_tokens: 0,
            error_count: 0,
        });
        model_stats.request_count += 1;
        model_stats.error_count += 1;
        
        // Record error
        data.errors.push(ErrorRecord {
            task,
            model: model.to_string(),
            error_type: error_type.to_string(),
            timestamp: Utc::now(),
        });
        
        // Keep only last 100 errors
        if data.errors.len() > 100 {
            let errors_len = data.errors.len();
            data.errors.drain(0..errors_len - 100);
        }
    }
    
    /// Record cache hit
    pub fn record_cache_hit(&self) {
        let mut data = self.data.write();
        data.cache_hits += 1;
    }
    
    /// Record cache miss
    pub fn record_cache_miss(&self) {
        let mut data = self.data.write();
        data.cache_misses += 1;
    }
    
    /// Record LLM routing success
    pub fn record_llm_routing_success(&self) {
        self.record_success(LLMTask::Routing, "routing", 0, 0);
    }
    
    /// Record LLM routing fallback to rules
    pub fn record_llm_routing_fallback(&self) {
        self.record_failure(LLMTask::Routing, "llm", "fallback_to_rules");
    }
    
    /// Get current metrics summary
    pub fn get_summary(&self) -> MetricsSummary {
        let data = self.data.read();
        
        let total_requests: u64 = data.request_counts.values().sum();
        let total_successes: u64 = data.success_counts.values().sum();
        let total_failures: u64 = data.failure_counts.values().sum();
        
        let success_rate = if total_requests > 0 {
            total_successes as f32 / total_requests as f32
        } else {
            0.0
        };
        
        let total_cache_requests = data.cache_hits + data.cache_misses;
        let cache_hit_rate = if total_cache_requests > 0 {
            data.cache_hits as f32 / total_cache_requests as f32
        } else {
            0.0
        };
        
        // Calculate average response time across all tasks
        let all_response_times: Vec<u64> = data.response_times.values()
            .flat_map(|times| times.iter().cloned())
            .collect();
        let avg_response_time_ms = if !all_response_times.is_empty() {
            all_response_times.iter().sum::<u64>() as f32 / all_response_times.len() as f32
        } else {
            0.0
        };
        
        // Build task breakdown
        let mut task_breakdown = HashMap::new();
        let default_response_times = vec![];
        let default_token_usage = vec![];
        
        for task in [LLMTask::Routing, LLMTask::Enhancement, LLMTask::Synthesis, LLMTask::Analysis] {
            let requests = *data.request_counts.get(&task).unwrap_or(&0);
            let successes = *data.success_counts.get(&task).unwrap_or(&0);
            let task_success_rate = if requests > 0 {
                successes as f32 / requests as f32
            } else {
                0.0
            };
            
            let response_times = data.response_times.get(&task).unwrap_or(&default_response_times);
            let task_avg_response_time = if !response_times.is_empty() {
                response_times.iter().sum::<u64>() as f32 / response_times.len() as f32
            } else {
                0.0
            };
            
            let token_usage = data.token_usage.get(&task).unwrap_or(&default_token_usage);
            let avg_tokens = if !token_usage.is_empty() {
                token_usage.iter().sum::<u32>() as f32 / token_usage.len() as f32
            } else {
                0.0
            };
            
            task_breakdown.insert(format!("{:?}", task), TaskMetrics {
                request_count: requests,
                success_rate: task_success_rate,
                avg_response_time_ms: task_avg_response_time,
                avg_tokens,
            });
        }
        
        // Build model performance
        let mut model_performance = HashMap::new();
        for (model, stats) in &data.model_stats {
            let error_rate = if stats.request_count > 0 {
                stats.error_count as f32 / stats.request_count as f32
            } else {
                0.0
            };
            
            let avg_response_time = if stats.request_count > 0 {
                stats.total_response_time as f32 / stats.request_count as f32
            } else {
                0.0
            };
            
            let tokens_per_second = if stats.total_response_time > 0 {
                (stats.total_tokens as f32 * 1000.0) / stats.total_response_time as f32
            } else {
                0.0
            };
            
            model_performance.insert(model.clone(), ModelPerformance {
                request_count: stats.request_count,
                avg_response_time_ms: avg_response_time,
                tokens_per_second,
                error_rate,
            });
        }
        
        // Calculate uptime
        let uptime_duration = Utc::now().signed_duration_since(data.start_time);
        let uptime_hours = uptime_duration.num_minutes() as f32 / 60.0;
        
        // Count errors in last hour
        let one_hour_ago = Utc::now() - Duration::hours(1);
        let errors_last_hour = data.errors.iter()
            .filter(|e| e.timestamp > one_hour_ago)
            .count() as u32;
        
        MetricsSummary {
            total_requests,
            total_successes,
            total_failures,
            success_rate,
            avg_response_time_ms,
            cache_hit_rate,
            task_breakdown,
            model_performance,
            uptime_hours,
            errors_last_hour,
        }
    }
    
    /// Reset all metrics (useful for testing)
    pub fn reset(&self) {
        let mut data = self.data.write();
        *data = MetricsData {
            start_time: Utc::now(),
            ..Default::default()
        };
    }
    
    /// Get recent errors
    pub fn get_recent_errors(&self, limit: usize) -> Vec<String> {
        let data = self.data.read();
        data.errors.iter()
            .rev()
            .take(limit)
            .map(|e| format!("{}: {} - {} ({})", 
                e.timestamp.format("%H:%M:%S"), 
                format!("{:?}", e.task), 
                e.model, 
                e.error_type))
            .collect()
    }
}

impl Default for LLMMetrics {
    fn default() -> Self {
        Self::new()
    }
}
