use serde::{Deserialize, Serialize};
use std::path::Path;
use anyhow::{Context, Result};

/// Configuration management for sensitive data
/// This module handles loading configuration from files that are excluded from Git
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SecretsConfig {
    pub database: DatabaseConfig,
    pub application: ApplicationConfig,
    pub mcp: McpConfig,
    pub cluster: ClusterConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DatabaseConfig {
    pub postgres_host: String,
    pub postgres_port: u16,
    pub postgres_db: String,
    pub postgres_user: String,
    pub postgres_password: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ApplicationConfig {
    pub app_port: u16,
    pub rust_log: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct McpConfig {
    pub server_executable: String,
    pub log_level: String,
    pub claude_config_path: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ClusterConfig {
    pub pi1_host: String,
    pub pi2_host: String,
    pub gpu_host: String,
    pub grafana_password: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SecurityConfig {
    pub jwt_secret: String,
    pub encryption_key: String,
}

impl SecretsConfig {
    /// Load configuration from the standard secrets file
    pub fn load() -> Result<Self> {
        Self::load_from_file("config/secrets.toml")
    }

    /// Load configuration from a specific file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.as_ref().display()))?;
        
        let config: SecretsConfig = toml::from_str(&content)
            .context("Failed to parse configuration file as TOML")?;
        
        Ok(config)
    }

    /// Get the database connection URL
    pub fn database_url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.database.postgres_user,
            self.database.postgres_password,
            self.database.postgres_host,
            self.database.postgres_port,
            self.database.postgres_db
        )
    }

    /// Load configuration with fallback to environment variables
    pub fn load_with_env_fallback() -> Result<Self> {
        // Try to load from file first
        if let Ok(config) = Self::load() {
            return Ok(config);
        }

        // Fallback to environment variables
        Self::from_env()
    }

    /// Create configuration from environment variables
    pub fn from_env() -> Result<Self> {
        use std::env;

        Ok(SecretsConfig {
            database: DatabaseConfig {
                postgres_host: env::var("POSTGRES_HOST").unwrap_or_else(|_| "localhost".to_string()),
                postgres_port: env::var("POSTGRES_PORT")
                    .unwrap_or_else(|_| "5432".to_string())
                    .parse()
                    .context("Invalid POSTGRES_PORT")?,
                postgres_db: env::var("POSTGRES_DB")
                    .context("POSTGRES_DB environment variable is required")?,
                postgres_user: env::var("POSTGRES_USER")
                    .context("POSTGRES_USER environment variable is required")?,
                postgres_password: env::var("POSTGRES_PASSWORD")
                    .context("POSTGRES_PASSWORD environment variable is required")?,
            },
            application: ApplicationConfig {
                app_port: env::var("APP_PORT")
                    .unwrap_or_else(|_| "8080".to_string())
                    .parse()
                    .context("Invalid APP_PORT")?,
                rust_log: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
            },
            mcp: McpConfig {
                server_executable: env::var("MCP_SERVER_PATH")
                    .unwrap_or_else(|_| "./target/release/agentic-mcp-server".to_string()),
                log_level: env::var("MCP_LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
                claude_config_path: env::var("CLAUDE_CONFIG_PATH")
                    .unwrap_or_else(|_| "claude_desktop_config.json".to_string()),
            },
            cluster: ClusterConfig {
                pi1_host: env::var("PI1_HOST").unwrap_or_else(|_| "localhost".to_string()),
                pi2_host: env::var("PI2_HOST").unwrap_or_else(|_| "localhost".to_string()),
                gpu_host: env::var("GPU_HOST").unwrap_or_else(|_| "localhost".to_string()),
                grafana_password: env::var("GRAFANA_PASSWORD")
                    .unwrap_or_else(|_| "admin".to_string()),
            },
            security: SecurityConfig {
                jwt_secret: env::var("JWT_SECRET")
                    .context("JWT_SECRET environment variable is required")?,
                encryption_key: env::var("ENCRYPTION_KEY")
                    .context("ENCRYPTION_KEY environment variable is required")?,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_url_generation() {
        let config = SecretsConfig {
            database: DatabaseConfig {
                postgres_host: "localhost".to_string(),
                postgres_port: 5432,
                postgres_db: "test_db".to_string(),
                postgres_user: "test_user".to_string(),
                postgres_password: "test_pass".to_string(),
            },
            application: ApplicationConfig {
                app_port: 8080,
                rust_log: "info".to_string(),
            },
            mcp: McpConfig {
                server_executable: "./test".to_string(),
                log_level: "info".to_string(),
                claude_config_path: "./test.json".to_string(),
            },
            cluster: ClusterConfig {
                pi1_host: "pi1".to_string(),
                pi2_host: "pi2".to_string(),
                gpu_host: "gpu".to_string(),
                grafana_password: "admin".to_string(),
            },
            security: SecurityConfig {
                jwt_secret: "secret".to_string(),
                encryption_key: "key".to_string(),
            },
        };

        let expected = "postgresql://test_user:test_pass@localhost:5432/test_db";
        assert_eq!(config.database_url(), expected);
    }
}
