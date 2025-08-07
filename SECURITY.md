# Security and Private Directory Management

## Overview

The Agentic Financial AI system implements comprehensive private directory management and centralized configuration to ensure sensitive information is properly handled and excluded from version control.

## 🔒 Private Directory Integration

The system supports a comprehensive private directory structure that separates all sensitive organizational data, personal configurations, and application memory from the public codebase.

### Quick Setup
```bash
# Run the automated setup script
./scripts/setup-private.sh

# Follow the interactive prompts to configure:
# - Personal mission and FIRE goals
# - Career objectives and community impact
# - API keys and services (optional)
```

### Key Features
- **Complete privacy** - sensitive data never leaves your control
- **Easy setup** - automated scripts handle initialization
- **Type-safe configuration** with proper error handling
- **Automatic fallbacks** for missing optional files
- **Secure file permissions** and validation

### Integration in Code
```rust
use agentic_core::PrivateConfig;

// Load private configuration
let config = PrivateConfig::load()?;

// Access organizational data
let mission = &config.organizational.mission_statement;
let fire_goals = &mission.fire_goals;

// Access Kaya persona
let kaya = &config.personas.kaya;
let personality = &kaya.personality;
```

## Security Architecture

### ✅ Protected Information
All sensitive configuration is centralized in files that are explicitly excluded from Git:

#### Private Directory Structure
```
private/
├── README.md                     # Comprehensive documentation
├── organizational/               # Personal mission and financial data
│   ├── mission_statement.toml    # Personal mission and values
│   ├── financial_profile.json    # FIRE goals and financial status
│   └── character_development.json # Professional accomplishments
├── personas/                     # AI persona configurations
│   └── kaya/                     # Kaya strategic consultant
│       ├── personality.toml      # Personality traits and behavior
│       ├── memory.json           # Conversation history and context
│       └── knowledge_base.json   # Specialized knowledge and frameworks
├── knowledge/                    # Personal knowledge base
│   ├── documents/                # Personal documents
│   ├── embeddings/               # Vector embeddings cache
│   └── cache/                    # Knowledge processing cache
├── memory/                       # Application memory and state
│   ├── conversation_history/     # Full conversation archives
│   ├── session_data/             # Application session state
│   └── decision_logs/            # Historical decisions and outcomes
├── configurations/               # Personal configurations
│   ├── api_keys.toml             # API keys and tokens
│   └── claude_desktop/           # Claude Desktop configurations
└── data/                         # Application data storage
    ├── database_backups/         # Database backup files
    ├── export_archives/          # Data export archives
    └── logs/                     # Application log files
```

#### Additional Protected Files
- **Database credentials** → `config/secrets.toml` & `.env`
- **API keys and tokens** → `private/configurations/api_keys.toml`
- **Host/deployment information** → `config/secrets.toml`
- **Generated certificates/keys** → `*.key`, `*.pem`, `*.crt`

### ✅ Protected Information
All sensitive configuration is centralized in files that are explicitly excluded from Git:

- **Database credentials** → `config/secrets.toml` & `.env`
- **API keys and tokens** → `private/configurations/api_keys.toml`
- **Organizational data** → `private/organizational/`
- **Persona configurations** → `private/personas/`
- **Personal knowledge** → `private/knowledge/`
- **Application memory** → `private/memory/`
- **Host/deployment information** → `config/secrets.toml`
- **Personal configurations** → `private/configurations/`
- **Generated certificates/keys** → `*.key`, `*.pem`, `*.crt`

### 🔒 Configuration Hierarchy

1. **`private/` directory** - Personal organizational data, personas, and memory (EXCLUDED from Git)
2. **`config/secrets.toml`** - Application configuration file (TOML format)
3. **`.env`** - Docker Compose environment variables
4. **Environment Variables** - Fallback for containerized deployments
5. **Hard-coded defaults** - Development-only fallbacks

## File Structure

```
agentic-rust/
├── config/
│   ├── secrets.toml          # ⚠️  SENSITIVE - not in Git
│   ├── secrets.toml.example  # ✅ Template - safe for Git
│   └── README.md             # ✅ Documentation
├── .env                      # ⚠️  SENSITIVE - not in Git
├── .env.example              # ✅ Template - safe for Git
├── .gitignore                # ✅ Protects sensitive files
└── infrastructure/
    └── database/
        ├── 000_create_user.sh     # ✅ Environment-based user creation
        └── 001_initial_schema.sql # ✅ No hard-coded credentials
```

## Setup Process

### 1. Initial Configuration

```bash
# Run the automated setup scripts
./scripts/setup-config.sh    # Application configuration
./scripts/setup-private.sh   # Private organizational data

# Or manually copy and edit templates
cp .env.example .env
cp config/secrets.toml.example config/secrets.toml
# Edit files with your actual values
```

### 2. Docker Deployment

```bash
# Uses .env for Docker Compose variables
docker-compose up -d
```

### 3. Application Usage

```rust
use agentic_core::{SecretsConfig, PrivateConfig};

// Load application configuration
let config = SecretsConfig::load_with_env_fallback()?;
let db_url = config.database_url();

// Load private organizational data
let private_config = PrivateConfig::load()?;
let mission = &private_config.organizational.mission_statement;
let kaya_persona = &private_config.personas.kaya;
```

## Migration from Hard-coded Values

### ✅ Completed
- Removed hard-coded database password from SQL schema
- Created environment-based user creation script
- Implemented centralized configuration management
- Updated .gitignore to protect all sensitive files

### 🔄 Migration Process
1. **Database initialization** now uses `000_create_user.sh` with environment variables
2. **Application configuration** uses `SecretsConfig` with fallback hierarchy
3. **Docker deployment** uses `.env` file for compose variables
4. **Development setup** uses `setup-config.sh` for easy initialization

## Best Practices

### For Developers
- **Never commit** files listed in sensitive sections of `.gitignore`
- **Use templates** (`.example` files) to understand configuration structure
- **Generate strong passwords** using `openssl rand -base64 32`
- **Rotate credentials** regularly, especially in production

### For Deployment
- **Environment-specific configs** for dev/staging/production
- **Secure storage** for configuration files (encrypted volumes, secret managers)
- **Principle of least privilege** for database users and application permissions
- **Audit access** to configuration files and credentials

### For Team Collaboration
- **Share templates** (`.example` files) via Git
- **Share actual configs** via secure channels (password managers, encrypted files)
- **Document requirements** in README files
- **Automate setup** with scripts like `setup-config.sh`

## Validation

To verify your configuration is properly secured:

```bash
# Check that sensitive files are in .gitignore
git check-ignore config/secrets.toml .env
# Should return the filenames (meaning they're ignored)

# Verify no sensitive data in Git history
git log --all --full-history -- config/secrets.toml
# Should return nothing

# Test configuration loading
cargo test config::tests
```

## Emergency Procedures

### If Credentials Are Compromised
1. **Immediate**: Change all affected passwords/keys
2. **Update**: All configuration files with new credentials
3. **Redeploy**: All services with new configuration
4. **Audit**: Git history to ensure no sensitive data was committed

### If Sensitive Files Are Accidentally Committed
1. **Immediate**: Change all exposed credentials
2. **Remove**: Files from Git history using `git filter-branch` or BFG
3. **Force push**: Updated history (coordinate with team)
4. **Update**: All deployed instances with new credentials

## Integration with External Systems

### Claude Desktop
- Configuration path specified in `config/secrets.toml`
- Absolute paths resolved at runtime
- Personal configs excluded from Git via `.gitignore`

### Database Connections
- Connection strings built from configuration
- Credentials injected at container startup
- No hard-coded passwords in SQL files

### Cluster Deployment
- Host information in configuration files
- Deployment scripts read from secure configs
- Generated credentials saved to excluded files

## Monitoring and Auditing

- **Configuration access**: Log when configuration files are read
- **Credential usage**: Monitor database connection attempts
- **File permissions**: Ensure configuration files have appropriate permissions
- **Git commits**: Use pre-commit hooks to prevent sensitive file commits
