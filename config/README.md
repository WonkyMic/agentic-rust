# Configuration Management

This directory contains configuration files for the Agentic Financial AI system. **These files contain sensitive information and should never be committed to version control.**

## Files

### `secrets.toml`
**⚠️ SENSITIVE - DO NOT COMMIT TO GIT**

Contains all sensitive configuration including:
- Database credentials
- API keys and passwords
- Host information for cluster deployment
- Security keys and secrets

Copy `secrets.toml.example` to `secrets.toml` and update with your actual values.

### `secrets.toml.example`
Template file showing the expected configuration structure. Safe to commit to Git.

## Usage

### In Rust Code

```rust
use agentic_core::SecretsConfig;

// Load configuration from config/secrets.toml
let config = SecretsConfig::load()?;

// Or load with environment variable fallback
let config = SecretsConfig::load_with_env_fallback()?;

// Get database URL
let db_url = config.database_url();
```

### With Docker Compose

The system can use either:
1. `.env` file for Docker Compose (recommended for development)
2. `config/secrets.toml` for application configuration

### Environment Variables

If `config/secrets.toml` is not available, the system will fall back to environment variables:

```bash
# Database
POSTGRES_HOST=localhost
POSTGRES_PORT=5432
POSTGRES_DB=agentic_org
POSTGRES_USER=agentic
POSTGRES_PASSWORD=your_password

# Application
APP_PORT=8080
RUST_LOG=info

# MCP Server
MCP_SERVER_PATH=/path/to/agentic-mcp-server
MCP_LOG_LEVEL=info
CLAUDE_CONFIG_PATH=/path/to/claude_desktop_config.json

# Cluster
PI1_HOST=your_pi1_host
PI2_HOST=your_pi2_host
GPU_HOST=your_gpu_host
GRAFANA_PASSWORD=your_grafana_password

# Security
JWT_SECRET=your_jwt_secret
ENCRYPTION_KEY=your_encryption_key
```

## Security Best Practices

1. **Never commit sensitive files**: Always ensure `secrets.toml` and actual `.env` files are in `.gitignore`
2. **Use strong passwords**: Generate secure random passwords for all services
3. **Rotate credentials**: Regularly update passwords and keys
4. **Limit access**: Only share configuration files with authorized team members
5. **Use environment-specific configs**: Different configurations for development, staging, and production

## Generating Secure Secrets

```bash
# Generate a strong password
openssl rand -base64 32

# Generate a JWT secret
openssl rand -hex 64

# Generate an encryption key
openssl rand -base64 32
```

## Backup and Recovery

- Keep secure backups of your configuration files
- Document the location of configuration files for your team
- Use a password manager or secure vault for sharing credentials
