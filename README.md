# Agentic Rust - Personal AI COO Assistant

> **A distributed, cluster-aware personal AI assistant designed to help achieve FIRE goals while building sustainable community solutions.**

[![Rust](https://github.com/rust-lang/rust/raw/master/src/etc/rust-logo-128x128-blk.png)](https://www.rust-lang.org/)

## 🚀 Quick Start

### Complete Setup (Recommended)

```bash
# Complete automated setup with private directory configuration
./scripts/run-complete-setup.sh

# Or step-by-step:
# 1. Set up private directory with your personal data
./scripts/setup-private.sh

# 2. Test the private directory system
./scripts/test/test-private.sh

# 3. Set up database with organizational context
./scripts/database/install.sh

# 4. Start all services
docker-compose up -d
```

### Local Development

```bash
# Windows (PowerShell)
.\scripts\windows\start.ps1

# Linux/macOS (Bash)
./scripts/linux/run.sh
```

### Pi Cluster Deployment

```bash
# Deploy to Raspberry Pi cluster with GPU host
./scripts/cluster/deploy-cluster.sh

# Test cluster functionality
./scripts/cluster/test-cluster.sh
```

## 📋 Features

### ✅ **Phase 1: Foundation** (Completed)
- **Core Architecture**: Modular Rust workspace with departments (Statistics, Research, Operations, Archive)
- **LLM Integration**: Ollama-based local LLM service with intelligent routing
- **Conversation Context**: Multi-turn conversation management with user preferences
- **Database Persistence**: PostgreSQL with comprehensive conversation and interaction logging
- **FIRE Goal Tracking**: Financial independence metrics and progress monitoring

### ✅ **Phase 2: Cluster Enhancement** (Completed)
- **Distributed Architecture**: Pi cluster + GPU host deployment with Tailscale networking
- **Intelligent Load Balancing**: GPU-first routing with CPU fallback and complexity analysis
- **Multi-Tier Caching**: L1 (local), L2 (cluster), L3 (GPU) caching strategy
- **Health Monitoring**: Automatic endpoint health checks with failover capabilities
- **ARM64 Optimization**: Docker containers optimized for Raspberry Pi deployment

### ✅ **Phase 3: Private Data Management** (Just Completed!)
- **Secure Private Directory**: Complete separation of personal data from public codebase
- **Organizational Context**: Mission statement, FIRE goals, and character development tracking
- **Kaya Persona**: Advanced AI assistant with personality, memory, and knowledge base
- **Database Integration**: Automated installation and backup systems for organizational data
- **Claude Desktop Integration**: MCP server with private context access

### 🔄 **Phase 4: Intelligence** (Next)
- Advanced learning from user interactions
- Predictive assistance for FIRE milestone achievement
- Community knowledge sharing and collaboration features

## 🔒 Privacy & Security

### Private Directory System
Your personal data is completely separated from the public codebase:

```
private/                          # 🚫 Never committed to Git
├── organizational/               # Your mission, goals, and progress
│   ├── mission_statement.toml   # Personal mission and values
│   ├── financial_profile.json   # FIRE goals and calculations
│   └── character_development.json # Professional growth tracking
├── personas/kaya/               # Kaya AI assistant configuration
│   ├── personality.toml         # Kaya's personality traits
│   ├── memory.json             # Conversation memory and context
│   └── knowledge_base.json     # Specialized knowledge
├── configurations/             # API keys and integrations
│   ├── api_keys.toml          # Secure API key storage
│   └── claude_desktop/        # Claude Desktop MCP configuration
└── data/                      # Application data and backups
    ├── database_backups/      # Automated database backups
    └── export_archives/       # Data export archives
```

### Security Features
- **🔒 File Permissions**: 700 (owner-only) permissions on private directory
- **🚫 Git Exclusion**: Private directory completely excluded from version control
- **🔐 Encrypted Storage**: API keys and sensitive data encrypted at rest
- **💾 Backup System**: Automated backup and restore capabilities
- **🧪 Validation**: Comprehensive test suite for security verification

## 🏗️ Architecture

### Core Services
- **CLI Interface**: Command-line interaction and batch processing
- **Orchestrator**: Central coordination and workflow management  
- **LLM Service**: Local and distributed AI inference with cluster awareness
- **Departments**: Specialized services (Statistics, Research, Operations, Archive)
- **Persistence**: Database and conversation management

### Deployment Options

#### 1. **Local Development**
```bash
# Single-machine setup with local Ollama
cargo run --bin agentic
```

#### 2. **Docker Development**
```bash
cd infrastructure/docker
docker-compose up
```

#### 3. **Pi Cluster Production**
```bash
# Distributed setup: Pi cluster + GPU host + Tailscale
./scripts/cluster/deploy-cluster.sh
```

## 📁 Project Structure

```
├── 🦀 **Rust Workspace**
│   ├── cli/                    # Command-line interface
│   ├── core/                   # Shared types and utilities
│   ├── llm-service/           # AI service with cluster support
│   ├── orchestrator/          # Main coordination service
│   ├── departments/           # Specialized AI departments
│   └── docs/                  # Documentation
│
├── 🏗️ **Infrastructure**
│   ├── docker/                # Container definitions
│   ├── cluster/               # Pi cluster configurations
│   ├── database/              # Schemas and migrations
│   └── helm/                  # Kubernetes charts (future)
│
├── 📜 **Scripts & Automation**
│   ├── windows/               # PowerShell scripts
│   ├── linux/                 # Bash scripts  
│   ├── cluster/               # Pi cluster management
│   └── test/                  # Testing utilities
│
└── 📚 **Documentation**
    ├── README.md              # This file
    ├── PROJECT_STRUCTURE.md   # Detailed structure guide
    └── cluster-environment-config.md  # Cluster setup guide
```

## 🛠️ Development

### Prerequisites
- **Rust** 1.70+ with Cargo
- **PostgreSQL** 14+ 
- **Ollama** (for local LLM)
- **Docker** (for containerized deployment)
- **Tailscale** (for cluster networking)

### Building
```bash
# Build all services
cargo build --release

# Build specific service
cargo build --package agentic-llm-service

# Run tests
cargo test
```

### Environment Setup
```bash
# Copy and configure environment
cp .env.example .env
# Edit .env with your configuration

# Initialize database
psql -f infrastructure/database/001_initial_schema.sql
```

## 🌐 Cluster Deployment

The system supports distributed deployment across a Raspberry Pi cluster with GPU acceleration:

### Hardware Requirements
- **Pi 1**: Database and Redis services (4GB+ RAM recommended)
- **Pi 2**: Application services (4GB+ RAM recommended)  
- **GPU Host**: LLM inference (RTX 3060/4060+ recommended)
- **Network**: Tailscale mesh for secure inter-node communication

### Deployment Process
```bash
# 1. Configure Tailscale on all nodes
tailscale up

# 2. Deploy cluster services
./scripts/cluster/deploy-cluster.sh

# 3. Pre-load LLM models on GPU host
./scripts/cluster/pull-models.sh

# 4. Test cluster functionality
./scripts/cluster/test-cluster.sh
```

## 🎯 FIRE Integration

The system is specifically designed to support Financial Independence, Retire Early (FIRE) goals:

- **Progress Tracking**: Monitor savings rate, investment growth, and milestone achievement
- **Intelligent Routing**: Statistics department for financial analysis, Research for investment strategies
- **Context Awareness**: Understands your financial profile and preferences
- **Goal Optimization**: AI-driven recommendations for accelerating FIRE timeline

## 🤝 Contributing

1. **Fork** the repository
2. **Create** a feature branch (`git checkout -b feature/amazing-feature`)
3. **Commit** your changes (`git commit -m 'Add amazing feature'`)
4. **Push** to the branch (`git push origin feature/amazing-feature`)
5. **Open** a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built with [Rust](https://www.rust-lang.org/) for performance and reliability
- Powered by [Ollama](https://ollama.ai/) for local LLM inference
- Inspired by the FIRE community and financial independence principles
- Designed for Raspberry Pi cluster deployment with ARM64 optimization

---

**Mission**: Transform theoretical concepts into practical applications that solve real-world problems, fostering community collaboration while maintaining unwavering standards of honesty, integrity, reliability, loyalty, and service.
