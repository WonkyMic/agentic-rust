use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

impl DatabaseConfig {
    /// Create a new database configuration from environment variables
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            host: env::var("POSTGRES_HOST").unwrap_or_else(|_| "localhost".to_string()),
            port: env::var("POSTGRES_PORT")
                .unwrap_or_else(|_| "5432".to_string())
                .parse()
                .unwrap_or(5432),
            database: env::var("POSTGRES_DB").unwrap_or_else(|_| "kaya_library".to_string()),
            username: env::var("POSTGRES_USER").unwrap_or_else(|_| "kaya".to_string()),
            password: env::var("POSTGRES_PASSWORD")
                .map_err(|_| anyhow::anyhow!("POSTGRES_PASSWORD environment variable is required"))?,
            max_connections: env::var("POSTGRES_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            min_connections: env::var("POSTGRES_MIN_CONNECTIONS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()
                .unwrap_or(1),
        })
    }

    /// Create a database configuration for development/testing
    pub fn development() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 5432,
            database: "kaya_library_dev".to_string(),
            username: "kaya_dev".to_string(),
            password: "development_password".to_string(),
            max_connections: 5,
            min_connections: 1,
        }
    }

    /// Create a database configuration for production
    pub fn production() -> Result<Self> {
        Self::from_env()
    }

    /// Generate a PostgreSQL connection string
    pub fn connection_string(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database
        )
    }

    /// Generate a connection string without the database name (for initial setup)
    pub fn admin_connection_string(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/postgres",
            self.username, self.password, self.host, self.port
        )
    }

    /// Load configuration from a file
    pub fn from_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// Save configuration to a file
    pub fn save_to_file(&self, path: &PathBuf) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Create a template configuration file for users
    pub fn create_template(path: &PathBuf) -> Result<()> {
        let template = Self {
            host: "localhost".to_string(),
            port: 5432,
            database: "kaya_library".to_string(),
            username: "your_username".to_string(),
            password: "your_password".to_string(),
            max_connections: 10,
            min_connections: 1,
        };
        
        let content = serde_json::to_string_pretty(&template)?;
        let template_content = format!(
            "// Kaya Library Database Configuration\n// Copy this file and rename to 'database-config.json'\n// Update the values with your PostgreSQL connection details\n\n{}",
            content
        );
        
        std::fs::write(path, template_content)?;
        Ok(())
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        if self.host.is_empty() {
            return Err(anyhow::anyhow!("Database host cannot be empty"));
        }
        
        if self.database.is_empty() {
            return Err(anyhow::anyhow!("Database name cannot be empty"));
        }
        
        if self.username.is_empty() {
            return Err(anyhow::anyhow!("Database username cannot be empty"));
        }
        
        if self.password.is_empty() {
            return Err(anyhow::anyhow!("Database password cannot be empty"));
        }
        
        if self.port == 0 {
            return Err(anyhow::anyhow!("Database port must be greater than 0"));
        }
        
        if self.max_connections == 0 {
            return Err(anyhow::anyhow!("Max connections must be greater than 0"));
        }
        
        if self.min_connections > self.max_connections {
            return Err(anyhow::anyhow!("Min connections cannot be greater than max connections"));
        }
        
        Ok(())
    }
}

#[derive(Debug)]
pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    pub fn new() -> Self {
        let config_dir = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("config");
        
        Self { config_dir }
    }

    pub fn with_config_dir(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    /// Initialize configuration directory and files
    pub fn init(&self) -> Result<()> {
        if !self.config_dir.exists() {
            std::fs::create_dir_all(&self.config_dir)?;
        }

        let template_path = self.config_dir.join("database-config.template.json");
        if !template_path.exists() {
            DatabaseConfig::create_template(&template_path)?;
        }

        Ok(())
    }

    /// Load database configuration
    pub fn load_database_config(&self) -> Result<DatabaseConfig> {
        let config_path = self.config_dir.join("database-config.json");
        
        if config_path.exists() {
            let config = DatabaseConfig::from_file(&config_path)?;
            config.validate()?;
            Ok(config)
        } else if env::var("POSTGRES_PASSWORD").is_ok() {
            // Try loading from environment variables
            DatabaseConfig::from_env()
        } else {
            Err(anyhow::anyhow!(
                "No database configuration found. Please create '{}' or set environment variables. Use 'database-config.template.json' as a starting point.",
                config_path.display()
            ))
        }
    }

    /// Get the path where database config should be saved
    pub fn database_config_path(&self) -> PathBuf {
        self.config_dir.join("database-config.json")
    }

    /// Get the template path
    pub fn database_template_path(&self) -> PathBuf {
        self.config_dir.join("database-config.template.json")
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_database_config_validation() {
        let mut config = DatabaseConfig::development();
        assert!(config.validate().is_ok());

        config.host = String::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_connection_string() {
        let config = DatabaseConfig::development();
        let conn_str = config.connection_string();
        assert!(conn_str.contains("postgresql://"));
        assert!(conn_str.contains("kaya_dev"));
    }

    #[test]
    fn test_config_manager() {
        let temp_dir = TempDir::new().unwrap();
        let config_manager = ConfigManager::with_config_dir(temp_dir.path().to_path_buf());
        
        assert!(config_manager.init().is_ok());
        assert!(config_manager.database_template_path().exists());
    }
}
