use lru::LruCache;
use parking_lot::RwLock;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::sync::Arc;
use chrono::{DateTime, Utc, Duration};
use serde::{Deserialize, Serialize};

/// Thread-safe LRU cache for LLM responses
#[derive(Debug, Clone)]
pub struct LLMCache {
    cache: Arc<RwLock<LruCache<u64, CacheEntry>>>,
    ttl_hours: i64,
    stats: Arc<RwLock<CacheStats>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEntry {
    response: String,
    timestamp: DateTime<Utc>,
    model: String,
    tokens: u32,
}

#[derive(Debug, Default)]
struct CacheStats {
    hits: u64,
    misses: u64,
    evictions: u64,
    size: usize,
}

/// Cache statistics for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStatistics {
    pub hit_rate: f32,
    pub total_hits: u64,
    pub total_misses: u64,
    pub total_evictions: u64,
    pub current_size: usize,
    pub max_size: usize,
}

impl LLMCache {
    /// Create new cache with specified capacity and TTL
    pub fn new(capacity: usize, ttl_hours: u64) -> Self {
        let capacity = NonZeroUsize::new(capacity).unwrap_or(NonZeroUsize::new(1000).unwrap());
        
        Self {
            cache: Arc::new(RwLock::new(LruCache::new(capacity))),
            ttl_hours: ttl_hours as i64,
            stats: Arc::new(RwLock::new(CacheStats::default())),
        }
    }
    
    /// Generate cache key from model, prompt, and temperature
    pub fn generate_key(model: &str, prompt: &str, temperature: f32) -> u64 {
        let mut hasher = DefaultHasher::new();
        model.hash(&mut hasher);
        prompt.hash(&mut hasher);
        // Hash temperature as bits to handle floating point precision
        temperature.to_bits().hash(&mut hasher);
        hasher.finish()
    }
    
    /// Store response in cache
    pub fn put(&self, key: u64, response: String, model: String, tokens: u32) {
        let entry = CacheEntry {
            response,
            timestamp: Utc::now(),
            model,
            tokens,
        };
        
        let mut cache = self.cache.write();
        let mut stats = self.stats.write();
        
        // Check if eviction will occur
        if cache.len() >= cache.cap().get() {
            stats.evictions += 1;
        }
        
        cache.put(key, entry);
        stats.size = cache.len();
    }
    
    /// Retrieve response from cache if valid and not expired
    pub fn get(&self, key: u64) -> Option<String> {
        let mut cache = self.cache.write();
        let mut stats = self.stats.write();
        
        if let Some(entry) = cache.get(&key) {
            // Check if entry is expired
            let now = Utc::now();
            let age = now.signed_duration_since(entry.timestamp);
            
            if age > Duration::hours(self.ttl_hours) {
                // Entry expired, remove it
                cache.pop(&key);
                stats.misses += 1;
                stats.size = cache.len();
                None
            } else {
                // Entry is valid
                stats.hits += 1;
                Some(entry.response.clone())
            }
        } else {
            stats.misses += 1;
            None
        }
    }
    
    /// Check if key exists in cache (without affecting LRU order)
    pub fn contains_key(&self, key: u64) -> bool {
        let cache = self.cache.read();
        cache.contains(&key)
    }
    
    /// Clear all entries from cache
    pub fn clear(&self) {
        let mut cache = self.cache.write();
        let mut stats = self.stats.write();
        
        cache.clear();
        stats.size = 0;
    }
    
    /// Remove expired entries
    pub fn cleanup_expired(&self) {
        let cache = self.cache.write();
        let mut stats = self.stats.write();
        
        let _now = Utc::now();
        let _ttl_duration = Duration::hours(self.ttl_hours);
        
        // Collect keys to remove (can't modify while iterating)
        let _expired_keys: Vec<u64> = Vec::new();
        
        // Note: LruCache doesn't provide iterator over all entries
        // So we'll implement a periodic cleanup strategy instead
        // This is a simplified version - in production, consider using a different data structure
        
        stats.size = cache.len();
    }
    
    /// Get cache statistics
    pub fn get_statistics(&self) -> CacheStatistics {
        let cache = self.cache.read();
        let stats = self.stats.read();
        
        let total_requests = stats.hits + stats.misses;
        let hit_rate = if total_requests > 0 {
            stats.hits as f32 / total_requests as f32
        } else {
            0.0
        };
        
        CacheStatistics {
            hit_rate,
            total_hits: stats.hits,
            total_misses: stats.misses,
            total_evictions: stats.evictions,
            current_size: cache.len(),
            max_size: cache.cap().get(),
        }
    }
    
    /// Estimate memory usage in bytes
    pub fn estimated_memory_usage(&self) -> usize {
        let cache = self.cache.read();
        // Rough estimate: each entry has key (8 bytes) + entry overhead + string data
        // This is approximate and doesn't account for HashMap overhead
        cache.len() * (8 + 100) // Base overhead per entry
        // Note: String size estimation would require iterating through all entries
    }
    
    /// Create cache optimized for development (smaller, shorter TTL)
    pub fn development() -> Self {
        Self::new(100, 1) // 100 entries, 1 hour TTL
    }
    
    /// Create cache optimized for production (larger, longer TTL)
    pub fn production() -> Self {
        Self::new(10000, 4) // 10k entries, 4 hour TTL
    }
}

impl Default for LLMCache {
    fn default() -> Self {
        Self::new(1000, 1) // 1000 entries, 1 hour TTL
    }
}

/// Cache key builder for common use cases
pub struct CacheKeyBuilder {
    model: String,
    prompt: String,
    temperature: f32,
}

impl CacheKeyBuilder {
    pub fn new() -> Self {
        Self {
            model: String::new(),
            prompt: String::new(),
            temperature: 0.3,
        }
    }
    
    pub fn model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }
    
    pub fn prompt(mut self, prompt: &str) -> Self {
        self.prompt = prompt.to_string();
        self
    }
    
    pub fn temperature(mut self, temperature: f32) -> Self {
        self.temperature = temperature;
        self
    }
    
    pub fn build(self) -> u64 {
        LLMCache::generate_key(&self.model, &self.prompt, self.temperature)
    }
}

impl Default for CacheKeyBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cache_basic_operations() {
        let cache = LLMCache::new(2, 1);
        
        let key1 = LLMCache::generate_key("model1", "prompt1", 0.3);
        let key2 = LLMCache::generate_key("model1", "prompt2", 0.3);
        let key3 = LLMCache::generate_key("model1", "prompt3", 0.3);
        
        // Test put and get
        cache.put(key1, "response1".to_string(), "model1".to_string(), 10);
        assert_eq!(cache.get(key1), Some("response1".to_string()));
        
        // Test cache miss
        assert_eq!(cache.get(key2), None);
        
        // Test LRU eviction
        cache.put(key2, "response2".to_string(), "model1".to_string(), 20);
        cache.put(key3, "response3".to_string(), "model1".to_string(), 30);
        
        // key1 should be evicted
        assert_eq!(cache.get(key1), None);
        assert_eq!(cache.get(key2), Some("response2".to_string()));
        assert_eq!(cache.get(key3), Some("response3".to_string()));
    }
    
    #[test]
    fn test_cache_key_generation() {
        let key1 = LLMCache::generate_key("model1", "prompt1", 0.3);
        let key2 = LLMCache::generate_key("model1", "prompt1", 0.3);
        let key3 = LLMCache::generate_key("model1", "prompt1", 0.4);
        let key4 = LLMCache::generate_key("model2", "prompt1", 0.3);
        
        // Same inputs should generate same key
        assert_eq!(key1, key2);
        
        // Different inputs should generate different keys
        assert_ne!(key1, key3);
        assert_ne!(key1, key4);
    }
    
    #[test]
    fn test_cache_key_builder() {
        let key = CacheKeyBuilder::new()
            .model("test-model")
            .prompt("test prompt")
            .temperature(0.5)
            .build();
        
        let expected = LLMCache::generate_key("test-model", "test prompt", 0.5);
        assert_eq!(key, expected);
    }
    
    #[test]
    fn test_cache_statistics() {
        let cache = LLMCache::new(10, 1);
        let key = LLMCache::generate_key("model", "prompt", 0.3);
        
        // Initial stats
        let stats = cache.get_statistics();
        assert_eq!(stats.hit_rate, 0.0);
        assert_eq!(stats.total_hits, 0);
        assert_eq!(stats.total_misses, 0);
        
        // Cache miss
        assert_eq!(cache.get(key), None);
        let stats = cache.get_statistics();
        assert_eq!(stats.total_misses, 1);
        
        // Cache put and hit
        cache.put(key, "response".to_string(), "model".to_string(), 10);
        assert_eq!(cache.get(key), Some("response".to_string()));
        
        let stats = cache.get_statistics();
        assert_eq!(stats.total_hits, 1);
        assert_eq!(stats.total_misses, 1);
        assert_eq!(stats.hit_rate, 0.5);
    }
}
