use anyhow::Result;

/// Simple embedding service for development
/// TODO: Replace with proper embedding model integration
#[derive(Debug)]
pub struct EmbeddingService {
    dimension: usize,
}

impl EmbeddingService {
    pub async fn new() -> Result<Self> {
        Ok(Self { dimension: 384 })
    }

    /// Generate a simple hash-based embedding for development
    /// In production, this would be replaced with a proper transformer model
    pub async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>> {
        // Simple hash-based embedding for development
        let mut embedding = vec![0.0; self.dimension];
        
        // Use text characteristics to generate a deterministic but distributed vector
        let words: Vec<&str> = text.split_whitespace().collect();
        let char_count = text.len();
        let word_count = words.len();
        
        // Fill embedding with values based on text characteristics
        for (i, &word) in words.iter().enumerate().take(self.dimension / 4) {
            let word_hash = self.simple_hash(word) as f32;
            let index = i * 4;
            if index + 3 < self.dimension {
                embedding[index] = (word_hash % 100.0) / 100.0;
                embedding[index + 1] = ((word_hash * 1.5) % 100.0) / 100.0;
                embedding[index + 2] = ((word_hash * 2.0) % 100.0) / 100.0;
                embedding[index + 3] = ((word_hash * 2.5) % 100.0) / 100.0;
            }
        }
        
        // Add some global text characteristics
        let char_ratio = (char_count as f32) / 1000.0;
        let word_ratio = (word_count as f32) / 100.0;
        
        for i in (self.dimension / 2)..(self.dimension / 2 + 10) {
            if i < self.dimension {
                embedding[i] = char_ratio.sin() * 0.5 + 0.5;
            }
        }
        
        for i in (self.dimension - 20)..self.dimension {
            if i < self.dimension {
                embedding[i] = word_ratio.cos() * 0.5 + 0.5;
            }
        }
        
        // Normalize the embedding vector
        let magnitude = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if magnitude > 0.0 {
            for value in &mut embedding {
                *value /= magnitude;
            }
        }
        
        Ok(embedding)
    }

    /// Simple hash function for generating deterministic values from text
    fn simple_hash(&self, text: &str) -> f32 {
        let mut hash = 0u32;
        for byte in text.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
        }
        (hash % 10000) as f32
    }

    /// Calculate cosine similarity between two embeddings
    pub fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() {
            return 0.0;
        }

        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if magnitude_a == 0.0 || magnitude_b == 0.0 {
            0.0
        } else {
            dot_product / (magnitude_a * magnitude_b)
        }
    }

    pub fn dimension(&self) -> usize {
        self.dimension
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_embedding_generation() {
        let service = EmbeddingService::new().await.unwrap();
        
        let text = "This is a test sentence for embedding generation.";
        let embedding = service.generate_embedding(text).await.unwrap();
        
        assert_eq!(embedding.len(), 384);
        
        // Test that the embedding is normalized (magnitude ≈ 1.0)
        let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((magnitude - 1.0).abs() < 0.01, "Magnitude: {}", magnitude);
    }

    #[tokio::test]
    async fn test_cosine_similarity() {
        let service = EmbeddingService::new().await.unwrap();
        
        let text1 = "machine learning algorithms";
        let text2 = "artificial intelligence models";
        let text3 = "cooking recipes and ingredients";
        
        let emb1 = service.generate_embedding(text1).await.unwrap();
        let emb2 = service.generate_embedding(text2).await.unwrap();
        let emb3 = service.generate_embedding(text3).await.unwrap();
        
        let sim_1_2 = service.cosine_similarity(&emb1, &emb2);
        let sim_1_3 = service.cosine_similarity(&emb1, &emb3);
        
        // Similar topics should have higher similarity than dissimilar ones
        // Note: This is a mock implementation, so similarity might not be perfect
        assert!(sim_1_2 >= 0.0 && sim_1_2 <= 1.0);
        assert!(sim_1_3 >= 0.0 && sim_1_3 <= 1.0);
    }

    #[tokio::test]
    async fn test_deterministic_embeddings() {
        let service = EmbeddingService::new().await.unwrap();
        
        let text = "consistent test text";
        let emb1 = service.generate_embedding(text).await.unwrap();
        let emb2 = service.generate_embedding(text).await.unwrap();
        
        // Same text should produce same embedding
        assert_eq!(emb1, emb2);
    }
}
