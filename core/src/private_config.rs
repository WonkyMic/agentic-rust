use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use std::fs;

/// Private configuration management for sensitive organizational data
/// This module handles loading configuration from the private/ directory
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PrivateConfig {
    pub organizational: OrganizationalPrivateConfig,
    pub personas: PersonasConfig,
    pub knowledge: KnowledgeConfig,
    pub api_keys: ApiKeysConfig,
    pub base_path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OrganizationalPrivateConfig {
    pub mission_statement: MissionStatement,
    pub financial_profile: serde_json::Value,
    pub character_development: serde_json::Value,
    pub performance_metrics: serde_json::Value,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MissionStatement {
    pub mission: MissionDetails,
    pub fire_goals: FireGoals,
    pub career_objectives: CareerObjectives,
    pub community_impact: CommunityImpact,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MissionDetails {
    pub statement: String,
    pub values: Vec<String>,
    pub objectives: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FireGoals {
    pub target_amount: u64,
    pub current_age: u32,
    pub target_age: u32,
    pub annual_expenses: u64,
    pub monthly_savings: u64,
    pub fire_method: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CareerObjectives {
    pub technical_skills: Vec<String>,
    pub leadership_goals: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CommunityImpact {
    pub contribution_areas: Vec<String>,
    pub impact_metrics: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PersonasConfig {
    pub kaya: KayaPersonaConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct KayaPersonaConfig {
    pub personality: serde_json::Value,
    pub memory: serde_json::Value,
    pub knowledge_base: serde_json::Value,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct KnowledgeConfig {
    pub documents_path: PathBuf,
    pub embeddings_path: PathBuf,
    pub cache_path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ApiKeysConfig {
    pub openai: Option<OpenAIConfig>,
    pub anthropic: Option<AnthropicConfig>,
    pub ollama: OllamaConfig,
    pub embedding_services: EmbeddingConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub organization_id: Option<String>,
    pub model_default: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AnthropicConfig {
    pub api_key: String,
    pub model_default: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OllamaConfig {
    pub base_url: String,
    pub default_model: String,
    pub timeout_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct EmbeddingConfig {
    pub provider: String,
    pub model: String,
    pub dimension: u32,
}

impl PrivateConfig {
    /// Load private configuration from the default private directory
    pub fn load() -> Result<Self> {
        Self::load_from_path("private")
    }

    /// Load private configuration from a specific directory
    pub fn load_from_path<P: AsRef<Path>>(base_path: P) -> Result<Self> {
        let base_path = base_path.as_ref().to_path_buf();
        
        // Verify the private directory exists
        if !base_path.exists() {
            return Err(anyhow::anyhow!(
                "Private configuration directory does not exist: {}. Please create it using the setup script.",
                base_path.display()
            ));
        }

        let organizational = Self::load_organizational(&base_path)?;
        let personas = Self::load_personas(&base_path)?;
        let knowledge = Self::load_knowledge_config(&base_path)?;
        let api_keys = Self::load_api_keys(&base_path)?;

        Ok(PrivateConfig {
            organizational,
            personas,
            knowledge,
            api_keys,
            base_path,
        })
    }

    fn load_organizational(base_path: &Path) -> Result<OrganizationalPrivateConfig> {
        let org_path = base_path.join("organizational");
        
        // Load mission statement
        let mission_content = fs::read_to_string(org_path.join("mission_statement.toml"))
            .context("Failed to read mission_statement.toml")?;
        let mission_statement: MissionStatement = toml::from_str(&mission_content)
            .context("Failed to parse mission_statement.toml")?;

        // Load financial profile
        let financial_content = fs::read_to_string(org_path.join("financial_profile.json"))
            .context("Failed to read financial_profile.json")?;
        let financial_profile: serde_json::Value = serde_json::from_str(&financial_content)
            .context("Failed to parse financial_profile.json")?;

        // Load character development
        let character_content = fs::read_to_string(org_path.join("character_development.json"))
            .context("Failed to read character_development.json")?;
        let character_development: serde_json::Value = serde_json::from_str(&character_content)
            .context("Failed to parse character_development.json")?;

        // Load performance metrics (optional)
        let performance_metrics = fs::read_to_string(org_path.join("performance_metrics.json"))
            .ok()
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_else(|| serde_json::json!({}));

        Ok(OrganizationalPrivateConfig {
            mission_statement,
            financial_profile,
            character_development,
            performance_metrics,
        })
    }

    fn load_personas(base_path: &Path) -> Result<PersonasConfig> {
        let personas_path = base_path.join("personas").join("kaya");

        // Load Kaya personality
        let personality_content = fs::read_to_string(personas_path.join("personality.toml"))
            .context("Failed to read kaya/personality.toml")?;
        let personality_toml: toml::Value = toml::from_str(&personality_content)
            .context("Failed to parse kaya/personality.toml")?;
        let personality = serde_json::to_value(personality_toml)
            .context("Failed to convert personality to JSON")?;

        // Load Kaya memory
        let memory_content = fs::read_to_string(personas_path.join("memory.json"))
            .context("Failed to read kaya/memory.json")?;
        let memory: serde_json::Value = serde_json::from_str(&memory_content)
            .context("Failed to parse kaya/memory.json")?;

        // Load Kaya knowledge base
        let knowledge_content = fs::read_to_string(personas_path.join("knowledge_base.json"))
            .context("Failed to read kaya/knowledge_base.json")?;
        let knowledge_base: serde_json::Value = serde_json::from_str(&knowledge_content)
            .context("Failed to parse kaya/knowledge_base.json")?;

        let kaya = KayaPersonaConfig {
            personality,
            memory,
            knowledge_base,
        };

        Ok(PersonasConfig { kaya })
    }

    fn load_knowledge_config(base_path: &Path) -> Result<KnowledgeConfig> {
        let knowledge_path = base_path.join("knowledge");
        
        Ok(KnowledgeConfig {
            documents_path: knowledge_path.join("documents"),
            embeddings_path: knowledge_path.join("embeddings"),
            cache_path: knowledge_path.join("cache"),
        })
    }

    fn load_api_keys(base_path: &Path) -> Result<ApiKeysConfig> {
        let api_keys_path = base_path.join("configurations").join("api_keys.toml");
        
        if !api_keys_path.exists() {
            // Return default configuration if file doesn't exist
            return Ok(ApiKeysConfig {
                openai: None,
                anthropic: None,
                ollama: OllamaConfig {
                    base_url: "http://localhost:11434".to_string(),
                    default_model: "llama2:13b".to_string(),
                    timeout_seconds: 300,
                },
                embedding_services: EmbeddingConfig {
                    provider: "sentence-transformers".to_string(),
                    model: "all-MiniLM-L6-v2".to_string(),
                    dimension: 384,
                },
            });
        }

        let content = fs::read_to_string(&api_keys_path)
            .context("Failed to read api_keys.toml")?;
        let config: ApiKeysConfig = toml::from_str(&content)
            .context("Failed to parse api_keys.toml")?;

        Ok(config)
    }

    /// Get the path to a specific organizational file
    pub fn organizational_file_path(&self, filename: &str) -> PathBuf {
        self.base_path.join("organizational").join(filename)
    }

    /// Get the path to a specific persona file
    pub fn persona_file_path(&self, persona: &str, filename: &str) -> PathBuf {
        self.base_path.join("personas").join(persona).join(filename)
    }

    /// Get the knowledge base documents directory
    pub fn knowledge_documents_path(&self) -> &PathBuf {
        &self.knowledge.documents_path
    }

    /// Get the conversation memory directory
    pub fn conversation_memory_path(&self) -> PathBuf {
        self.base_path.join("memory").join("conversation_history")
    }

    /// Save updated organizational data
    pub fn save_organizational_data(&self, data: &serde_json::Value, filename: &str) -> Result<()> {
        let file_path = self.organizational_file_path(filename);
        let content = serde_json::to_string_pretty(data)?;
        fs::write(file_path, content)?;
        Ok(())
    }

    /// Save updated persona memory
    pub fn save_persona_memory(&self, persona: &str, memory: &serde_json::Value) -> Result<()> {
        let file_path = self.persona_file_path(persona, "memory.json");
        let content = serde_json::to_string_pretty(memory)?;
        fs::write(file_path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_private_config_structure() {
        // Test that the configuration structure is valid
        let config = PrivateConfig {
            organizational: OrganizationalPrivateConfig {
                mission_statement: MissionStatement {
                    mission: MissionDetails {
                        statement: "Test mission".to_string(),
                        values: vec!["Test value".to_string()],
                        objectives: vec!["Test objective".to_string()],
                    },
                    fire_goals: FireGoals {
                        target_amount: 1000000,
                        current_age: 30,
                        target_age: 40,
                        annual_expenses: 50000,
                        monthly_savings: 5000,
                        fire_method: "4_percent_rule".to_string(),
                    },
                    career_objectives: CareerObjectives {
                        technical_skills: vec!["Rust".to_string()],
                        leadership_goals: vec!["Mentoring".to_string()],
                    },
                    community_impact: CommunityImpact {
                        contribution_areas: vec!["Open source".to_string()],
                        impact_metrics: vec!["Projects contributed".to_string()],
                    },
                },
                financial_profile: serde_json::json!({}),
                character_development: serde_json::json!({}),
                performance_metrics: serde_json::json!({}),
            },
            personas: PersonasConfig {
                kaya: KayaPersonaConfig {
                    personality: serde_json::json!({}),
                    memory: serde_json::json!({}),
                    knowledge_base: serde_json::json!({}),
                },
            },
            knowledge: KnowledgeConfig {
                documents_path: PathBuf::from("/tmp/docs"),
                embeddings_path: PathBuf::from("/tmp/embeddings"),
                cache_path: PathBuf::from("/tmp/cache"),
            },
            api_keys: ApiKeysConfig {
                openai: None,
                anthropic: None,
                ollama: OllamaConfig {
                    base_url: "http://localhost:11434".to_string(),
                    default_model: "llama2".to_string(),
                    timeout_seconds: 300,
                },
                embedding_services: EmbeddingConfig {
                    provider: "local".to_string(),
                    model: "test".to_string(),
                    dimension: 384,
                },
            },
            base_path: PathBuf::from("/tmp"),
        };

        assert_eq!(config.base_path, PathBuf::from("/tmp"));
    }
}
