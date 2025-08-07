# Agentic Rust - System Architecture Documentation

> **Comprehensive architecture documentation for the Agentic Financial AI system. This document provides complete context for any AI system to understand and continue development.**

## 📊 System Overview

The Agentic Rust system is a distributed, privacy-focused personal AI assistant designed to help users achieve Financial Independence, Retire Early (FIRE) goals while building sustainable community solutions. The architecture emphasizes data privacy, modularity, and scalability across multiple deployment environments.

### Core Design Principles

1. **Privacy First**: Complete separation of personal data from public codebase
2. **Modular Architecture**: Department-based AI specialists with clear responsibilities
3. **Distributed Deployment**: Supports single-machine, Pi cluster, and hybrid configurations
4. **Data Persistence**: Comprehensive database integration with backup/restore capabilities
5. **AI Integration**: Multiple LLM backends with intelligent routing and fallback

## 🏗️ High-Level System Architecture

```mermaid
graph TB
    subgraph "User Interfaces"
        UI1[Claude Desktop<br/>MCP Integration]
        UI2[Web API<br/>REST Interface]
        UI3[CLI Tool<br/>Direct Commands]
    end

    subgraph "Core Services Layer"
        MCP[MCP Server<br/>Model Context Protocol]
        API[API Server<br/>HTTP REST API]
        CLI[CLI Application<br/>Command Line Interface]
    end

    subgraph "Business Logic Layer"
        ORCH[Orchestrator<br/>Request Routing & Coordination]
        
        subgraph "AI Departments"
            STAT[Statistics Dept<br/>Data Analysis]
            RES[Research Dept<br/>Information Gathering]
            OPS[Operations Dept<br/>Task Execution]
            ARCH[Archive Dept<br/>Knowledge Management]
        end
        
        KAYA[Kaya Persona<br/>Strategic Advisor]
    end

    subgraph "Infrastructure Layer"
        LLM[LLM Service<br/>Ollama Integration]
        CACHE[Caching Layer<br/>Multi-tier Strategy]
        DB[(PostgreSQL<br/>with pgvector)]
        PRIV[Private Config<br/>Secure Data Access]
    end

    subgraph "Data Layer"
        subgraph "Public Data"
            CONFIG[Application Config<br/>TOML/JSON]
            SCHEMA[Database Schema<br/>SQL Migrations]
        end
        
        subgraph "Private Data" 
            ORG[Organizational Data<br/>Mission, FIRE Goals]
            PERSONA[Kaya Configuration<br/>Personality, Memory]
            KEYS[API Keys<br/>Service Credentials]
            BACKUP[Database Backups<br/>Export Archives]
        end
    end

    %% User Interface Connections
    UI1 --> MCP
    UI2 --> API
    UI3 --> CLI

    %% Service Layer Connections
    MCP --> ORCH
    API --> ORCH
    CLI --> ORCH

    %% Business Logic Connections
    ORCH --> STAT
    ORCH --> RES
    ORCH --> OPS
    ORCH --> ARCH
    ORCH --> KAYA

    %% Infrastructure Connections
    STAT --> LLM
    RES --> LLM
    OPS --> LLM
    ARCH --> LLM
    KAYA --> LLM

    ORCH --> CACHE
    ORCH --> DB
    ORCH --> PRIV

    %% Data Layer Connections
    PRIV --> ORG
    PRIV --> PERSONA
    PRIV --> KEYS
    DB --> BACKUP

    %% Styling
    classDef userInterface fill:#e1f5fe
    classDef coreService fill:#f3e5f5
    classDef businessLogic fill:#e8f5e8
    classDef infrastructure fill:#fff3e0
    classDef publicData fill:#f5f5f5
    classDef privateData fill:#ffebee

    class UI1,UI2,UI3 userInterface
    class MCP,API,CLI coreService
    class ORCH,STAT,RES,OPS,ARCH,KAYA businessLogic
    class LLM,CACHE,DB,PRIV infrastructure
    class CONFIG,SCHEMA publicData
    class ORG,PERSONA,KEYS,BACKUP privateData
```

## 🗂️ Directory Structure & Component Mapping

```mermaid
graph LR
    subgraph "Workspace Root"
        ROOT[agentic-rust/]
    end

    subgraph "Core Components"
        CORE[core/<br/>Shared libraries]
        ORCH_DIR[orchestrator/<br/>Central coordination]
        API_DIR[api-server/<br/>HTTP REST API]
        CLI_DIR[cli/<br/>Command line tool]
        MCP_DIR[mcp-server/<br/>Claude integration]
        LLM_DIR[llm-service/<br/>LLM abstraction]
    end

    subgraph "Department Modules"
        DEPT[departments/]
        STAT_DIR[statistics/<br/>Data analysis]
        LIB_DIR[library/<br/>Research & knowledge]
    end

    subgraph "Infrastructure"
        INFRA[infrastructure/]
        DB_DIR[database/<br/>Schema & migrations]
        DOCKER_DIR[docker/<br/>Container configs]
        HELM_DIR[helm/<br/>K8s deployments]
    end

    subgraph "Configuration & Scripts"
        SCRIPTS[scripts/<br/>Automation tools]
        CONFIG_DIR[config/<br/>Public configuration]
        PRIVATE_DIR[private/<br/>🔒 Personal data]
    end

    subgraph "Deployment"
        DEPLOY[deploy/<br/>Deployment scripts]
        TARGET[target/<br/>Compiled binaries]
    end

    ROOT --> CORE
    ROOT --> ORCH_DIR
    ROOT --> API_DIR
    ROOT --> CLI_DIR
    ROOT --> MCP_DIR
    ROOT --> LLM_DIR
    ROOT --> DEPT
    ROOT --> INFRA
    ROOT --> SCRIPTS
    ROOT --> CONFIG_DIR
    ROOT --> PRIVATE_DIR
    ROOT --> DEPLOY
    ROOT --> TARGET

    DEPT --> STAT_DIR
    DEPT --> LIB_DIR

    INFRA --> DB_DIR
    INFRA --> DOCKER_DIR
    INFRA --> HELM_DIR

    %% Styling
    classDef root fill:#e3f2fd
    classDef core fill:#e8f5e8
    classDef dept fill:#fff3e0
    classDef infra fill:#f3e5f5
    classDef config fill:#f5f5f5
    classDef private fill:#ffebee

    class ROOT root
    class CORE,ORCH_DIR,API_DIR,CLI_DIR,MCP_DIR,LLM_DIR core
    class DEPT,STAT_DIR,LIB_DIR dept
    class INFRA,DB_DIR,DOCKER_DIR,HELM_DIR infra
    class SCRIPTS,CONFIG_DIR,DEPLOY,TARGET config
    class PRIVATE_DIR private
```

## 🔄 Data Flow Architecture

```mermaid
sequenceDiagram
    participant U as User
    participant C as Claude Desktop
    participant M as MCP Server
    participant O as Orchestrator
    participant K as Kaya Persona
    participant D as AI Department
    participant L as LLM Service
    participant DB as Database
    participant P as Private Config

    Note over U,P: User Request Flow with Private Context

    U->>C: "Help me plan my FIRE strategy"
    C->>M: MCP Tool Call: ask_kaya
    
    M->>P: Load private configuration
    P-->>M: Mission, FIRE goals, Kaya persona
    
    M->>O: Process request with private context
    O->>K: Initialize Kaya with user context
    
    K->>P: Load personality & memory
    P-->>K: Personality traits, conversation history
    
    K->>O: Determine required departments
    O->>D: Route to Statistics Dept for FIRE analysis
    
    D->>DB: Query financial history
    DB-->>D: Historical data & progress
    
    D->>L: Generate FIRE analysis with context
    L-->>D: Analysis results
    
    D-->>O: Department response
    O->>K: Coordinate response with Kaya persona
    
    K->>DB: Store conversation in memory
    K-->>O: Strategic advice response
    
    O-->>M: Formatted response
    M-->>C: MCP Tool Response
    C-->>U: "Based on your goal of $3.75M by age 45..."

    Note over U,P: Privacy: Personal data never leaves private directory
```

## 🏠 Deployment Architecture

### Single Machine Deployment

```mermaid
graph TB
    subgraph "Single Host Machine"
        subgraph "Docker Compose Services"
            PG[(PostgreSQL<br/>+pgvector)]
            OL[Ollama<br/>LLM Service]
            API[API Server<br/>:8080]
            MCP[MCP Server<br/>Claude Integration]
        end
        
        subgraph "File System"
            PRIV[private/<br/>🔒 Personal Data]
            CONF[config/<br/>Public Config]
            TARGET[target/<br/>Compiled Binaries]
        end
        
        subgraph "External Integrations"
            CLAUDE[Claude Desktop<br/>Local Installation]
            WEB[Web Browser<br/>API Access]
        end
    end

    CLAUDE --> MCP
    WEB --> API
    MCP --> PRIV
    API --> PG
    MCP --> OL
    API --> OL

    %% Styling
    classDef docker fill:#e3f2fd
    classDef filesystem fill:#f5f5f5
    classDef external fill:#e8f5e8
    classDef private fill:#ffebee

    class PG,OL,API,MCP docker
    class CONF,TARGET filesystem
    class PRIV private
    class CLAUDE,WEB external
```

### Pi Cluster Deployment

```mermaid
graph TB
    subgraph "GPU Host (x86_64)"
        GPU_OL[Ollama<br/>GPU Accelerated]
        GPU_CACHE[L3 Cache<br/>GPU Tier]
    end

    subgraph "Pi Cluster Management"
        PI_MAIN[Pi1: Main Services<br/>API, Database, MCP]
        PI_APP[Pi2: Application Logic<br/>Departments, Orchestrator]
        PI_BACKUP[Pi3: Backup & Monitoring<br/>Health Checks, Archives]
    end

    subgraph "Shared Infrastructure"
        TAILSCALE[Tailscale VPN<br/>Secure Networking]
        HELM[Helm Charts<br/>K8s Deployment]
        MONITOR[Monitoring<br/>Health & Metrics]
    end

    subgraph "Load Balancing Strategy"
        LB[Intelligent Router]
        L1[L1 Cache<br/>Local]
        L2[L2 Cache<br/>Cluster]
    end

    PI_MAIN --> LB
    PI_APP --> LB
    LB --> L1
    LB --> L2
    LB --> GPU_CACHE
    
    L1 -.-> L2
    L2 -.-> GPU_CACHE
    GPU_CACHE --> GPU_OL

    TAILSCALE --> PI_MAIN
    TAILSCALE --> PI_APP
    TAILSCALE --> PI_BACKUP
    TAILSCALE --> GPU_OL

    %% Styling
    classDef gpu fill:#ffeb3b
    classDef pi fill:#4caf50
    classDef shared fill:#2196f3
    classDef cache fill:#ff9800

    class GPU_OL,GPU_CACHE gpu
    class PI_MAIN,PI_APP,PI_BACKUP pi
    class TAILSCALE,HELM,MONITOR shared
    class LB,L1,L2 cache
```

## 🔒 Private Data Architecture

```mermaid
graph TB
    subgraph "Public Repository (GitHub)"
        PUB_CODE[Source Code<br/>Rust Applications]
        PUB_CONF[Public Config<br/>Templates & Defaults]
        PUB_DOCS[Documentation<br/>Architecture & APIs]
        PUB_SCRIPTS[Setup Scripts<br/>Installation & Deployment]
    end

    subgraph "Local Private Directory (Git Ignored)"
        PRIVATE[private/]
        
        subgraph "Organizational Data"
            MISSION[mission_statement.toml<br/>Values, Objectives]
            FINANCIAL[financial_profile.json<br/>FIRE Goals & Progress]
            CHARACTER[character_development.json<br/>Professional Growth]
        end
        
        subgraph "Kaya Persona"
            PERSONALITY[personality.toml<br/>Traits & Communication]
            MEMORY[memory.json<br/>Conversation History]
            KNOWLEDGE[knowledge_base.json<br/>Specialized Knowledge]
        end
        
        subgraph "Configuration & Data"
            API_KEYS[api_keys.toml<br/>Service Credentials]
            CLAUDE_CONF[claude_desktop_config.json<br/>MCP Integration]
            BACKUPS[database_backups/<br/>Automated Archives]
        end
    end

    subgraph "Security Boundary"
        GITIGNORE[.gitignore<br/>Excludes private/]
        PERMS[File Permissions<br/>700/600 (Owner Only)]
        ENCRYPTION[Data at Rest<br/>Encrypted Storage]
    end

    subgraph "Application Runtime"
        RUST_APP[Rust Applications]
        PRIV_CONFIG[Private Config Module]
        DATABASE[(PostgreSQL)]
    end

    PUB_CODE -.-> RUST_APP
    PRIVATE --> PRIV_CONFIG
    PRIV_CONFIG --> RUST_APP
    RUST_APP --> DATABASE
    DATABASE --> BACKUPS

    GITIGNORE -.-> PRIVATE
    PERMS -.-> PRIVATE
    ENCRYPTION -.-> PRIVATE

    %% Styling
    classDef public fill:#e8f5e8
    classDef private fill:#ffebee
    classDef security fill:#fff3e0
    classDef runtime fill:#e3f2fd

    class PUB_CODE,PUB_CONF,PUB_DOCS,PUB_SCRIPTS public
    class PRIVATE,MISSION,FINANCIAL,CHARACTER,PERSONALITY,MEMORY,KNOWLEDGE,API_KEYS,CLAUDE_CONF,BACKUPS private
    class GITIGNORE,PERMS,ENCRYPTION security
    class RUST_APP,PRIV_CONFIG,DATABASE runtime
```

## 🤖 AI Department Architecture

```mermaid
graph LR
    subgraph "Orchestrator Core"
        ROUTER[Request Router<br/>Intent Classification]
        COORD[Department Coordinator<br/>Response Aggregation]
        CONTEXT[Context Manager<br/>Conversation State]
    end

    subgraph "Statistics Department"
        STAT_CORE[Statistics Core]
        FIRE_CALC[FIRE Calculator<br/>Financial Analysis]
        PROGRESS[Progress Tracker<br/>Goal Monitoring]
        METRICS[Metrics Analyzer<br/>Performance Insights]
    end

    subgraph "Research Department"
        RES_CORE[Research Core]
        WEB_SEARCH[Web Research<br/>Information Gathering]
        DOC_ANALYSIS[Document Analysis<br/>Knowledge Extraction]
        TREND_MONITOR[Trend Monitoring<br/>Market Analysis]
    end

    subgraph "Operations Department"
        OPS_CORE[Operations Core]
        TASK_EXEC[Task Executor<br/>Action Implementation]
        WORKFLOW[Workflow Manager<br/>Process Automation]
        INTEGRATION[External Integrations<br/>API Connections]
    end

    subgraph "Archive Department"
        ARCH_CORE[Archive Core]
        KNOWLEDGE_BASE[Knowledge Base<br/>Information Storage]
        CONVERSATION_LOG[Conversation Logs<br/>Interaction History]
        BACKUP_MGR[Backup Manager<br/>Data Preservation]
    end

    subgraph "Kaya Persona System"
        KAYA_CORE[Kaya Core Engine]
        PERSONALITY_ENGINE[Personality Engine<br/>Trait-based Responses]
        MEMORY_SYSTEM[Memory System<br/>Context Retention]
        STRATEGIC_ADVISOR[Strategic Advisor<br/>Long-term Planning]
    end

    ROUTER --> STAT_CORE
    ROUTER --> RES_CORE
    ROUTER --> OPS_CORE
    ROUTER --> ARCH_CORE
    ROUTER --> KAYA_CORE

    COORD <-- STAT_CORE
    COORD <-- RES_CORE
    COORD <-- OPS_CORE
    COORD <-- ARCH_CORE
    COORD <-- KAYA_CORE

    CONTEXT <--> ROUTER
    CONTEXT <--> COORD

    %% Internal Department Connections
    STAT_CORE --> FIRE_CALC
    STAT_CORE --> PROGRESS
    STAT_CORE --> METRICS

    RES_CORE --> WEB_SEARCH
    RES_CORE --> DOC_ANALYSIS
    RES_CORE --> TREND_MONITOR

    OPS_CORE --> TASK_EXEC
    OPS_CORE --> WORKFLOW
    OPS_CORE --> INTEGRATION

    ARCH_CORE --> KNOWLEDGE_BASE
    ARCH_CORE --> CONVERSATION_LOG
    ARCH_CORE --> BACKUP_MGR

    KAYA_CORE --> PERSONALITY_ENGINE
    KAYA_CORE --> MEMORY_SYSTEM
    KAYA_CORE --> STRATEGIC_ADVISOR

    %% Styling
    classDef orchestrator fill:#e3f2fd
    classDef statistics fill:#e8f5e8
    classDef research fill:#fff3e0
    classDef operations fill:#f3e5f5
    classDef archive fill:#fafafa
    classDef kaya fill:#ffebee

    class ROUTER,COORD,CONTEXT orchestrator
    class STAT_CORE,FIRE_CALC,PROGRESS,METRICS statistics
    class RES_CORE,WEB_SEARCH,DOC_ANALYSIS,TREND_MONITOR research
    class OPS_CORE,TASK_EXEC,WORKFLOW,INTEGRATION operations
    class ARCH_CORE,KNOWLEDGE_BASE,CONVERSATION_LOG,BACKUP_MGR archive
    class KAYA_CORE,PERSONALITY_ENGINE,MEMORY_SYSTEM,STRATEGIC_ADVISOR kaya
```

## 🗄️ Database Schema Architecture

```mermaid
erDiagram
    USERS {
        uuid id PK
        string username UK
        string email
        jsonb preferences
        timestamp created_at
        timestamp updated_at
    }

    CONVERSATIONS {
        uuid id PK
        uuid user_id FK
        string title
        jsonb metadata
        timestamp created_at
        timestamp updated_at
    }

    MESSAGES {
        uuid id PK
        uuid conversation_id FK
        string role
        text content
        jsonb metadata
        timestamp created_at
    }

    FIRE_GOALS {
        uuid id PK
        uuid user_id FK
        decimal target_amount
        integer current_age
        integer target_age
        decimal annual_expenses
        decimal monthly_savings
        jsonb calculation_data
        timestamp created_at
        timestamp updated_at
    }

    FIRE_PROGRESS {
        uuid id PK
        uuid goal_id FK
        decimal current_net_worth
        decimal monthly_income
        decimal monthly_expenses
        decimal savings_rate
        decimal years_remaining
        date recorded_date
        timestamp created_at
    }

    DEPARTMENT_INTERACTIONS {
        uuid id PK
        uuid conversation_id FK
        string department_name
        text request
        text response
        jsonb metadata
        integer processing_time_ms
        timestamp created_at
    }

    KNOWLEDGE_BASE {
        uuid id PK
        uuid user_id FK
        string category
        string title
        text content
        vector embedding
        jsonb metadata
        timestamp created_at
        timestamp updated_at
    }

    KAYA_MEMORY {
        uuid id PK
        uuid user_id FK
        string memory_type
        text content
        decimal confidence_score
        jsonb context
        timestamp created_at
        timestamp updated_at
    }

    PERSONAL_GOALS {
        uuid id PK
        uuid user_id FK
        string category
        string title
        text description
        string status
        date target_date
        jsonb progress_data
        timestamp created_at
        timestamp updated_at
    }

    API_USAGE_LOGS {
        uuid id PK
        uuid user_id FK
        string endpoint
        string method
        jsonb request_data
        jsonb response_data
        integer status_code
        integer processing_time_ms
        timestamp created_at
    }

    USERS ||--o{ CONVERSATIONS : "has many"
    USERS ||--o{ FIRE_GOALS : "has many"
    USERS ||--o{ KNOWLEDGE_BASE : "has many"
    USERS ||--o{ KAYA_MEMORY : "has many"
    USERS ||--o{ PERSONAL_GOALS : "has many"
    USERS ||--o{ API_USAGE_LOGS : "has many"
    
    CONVERSATIONS ||--o{ MESSAGES : "contains"
    CONVERSATIONS ||--o{ DEPARTMENT_INTERACTIONS : "logs"
    
    FIRE_GOALS ||--o{ FIRE_PROGRESS : "tracks"
```

## 🔧 Technology Stack

### Core Technologies

| Component | Technology | Purpose | Version |
|-----------|------------|---------|---------|
| **Language** | Rust | Systems programming, performance, safety | 1.70+ |
| **Web Framework** | Axum | HTTP server, REST APIs | 0.7+ |
| **Database** | PostgreSQL + pgvector | Data persistence, vector operations | 15+ |
| **Containerization** | Docker + Docker Compose | Service orchestration | 24+ |
| **LLM Integration** | Ollama | Local language model hosting | Latest |
| **Orchestration** | Kubernetes (optional) | Cluster deployment | 1.28+ |

### AI & ML Stack

| Component | Purpose | Implementation |
|-----------|---------|----------------|
| **LLM Backend** | Language model inference | Ollama with multiple model support |
| **Vector Database** | Semantic search, embeddings | pgvector extension for PostgreSQL |
| **Embedding Models** | Text vectorization | sentence-transformers via Python bridge |
| **Caching** | Performance optimization | Multi-tier Redis-like caching |
| **Model Context Protocol** | Claude Desktop integration | Custom MCP server implementation |

### Infrastructure & Deployment

| Component | Purpose | Technology |
|-----------|---------|------------|
| **Container Registry** | Image storage | Docker Hub / Local registry |
| **Service Mesh** | Cluster networking | Tailscale VPN |
| **Monitoring** | Health & performance | Custom Rust metrics + Prometheus |
| **Package Management** | Helm charts | Kubernetes deployments |
| **ARM64 Support** | Raspberry Pi deployment | Multi-arch Docker builds |

## 🚀 Setup and Development Flow

### Initial Setup Process

```mermaid
flowchart TD
    START([Start Setup]) --> CHECK_PREREQ{Prerequisites<br/>Available?}
    
    CHECK_PREREQ -->|No| INSTALL_DEPS[Install Dependencies<br/>Docker, Rust, Git]
    CHECK_PREREQ -->|Yes| SETUP_PRIVATE[Setup Private Directory<br/>Interactive Configuration]
    
    INSTALL_DEPS --> SETUP_PRIVATE
    
    SETUP_PRIVATE --> COLLECT_DATA[Collect Personal Data<br/>Mission, FIRE Goals, Values]
    COLLECT_DATA --> CREATE_KAYA[Configure Kaya Persona<br/>Personality, Memory, Knowledge]
    CREATE_KAYA --> SETUP_API_KEYS[Configure API Keys<br/>Optional: OpenAI, Anthropic]
    
    SETUP_API_KEYS --> TEST_PRIVATE[Test Private Directory<br/>Validation & Security Checks]
    
    TEST_PRIVATE -->|Fail| FIX_ISSUES[Fix Configuration Issues]
    FIX_ISSUES --> TEST_PRIVATE
    
    TEST_PRIVATE -->|Pass| BUILD_RUST[Build Rust Applications<br/>Release Mode Compilation]
    
    BUILD_RUST --> SETUP_DB[Setup Database<br/>Schema + Private Data Loading]
    SETUP_DB --> START_SERVICES[Start Docker Services<br/>PostgreSQL, Ollama, APIs]
    
    START_SERVICES --> CONFIGURE_CLAUDE[Configure Claude Desktop<br/>MCP Integration Setup]
    
    CONFIGURE_CLAUDE --> VERIFY_SYSTEM[System Verification<br/>End-to-end Testing]
    
    VERIFY_SYSTEM -->|Success| READY([System Ready])
    VERIFY_SYSTEM -->|Issues| DEBUG[Debug & Fix Issues]
    DEBUG --> VERIFY_SYSTEM

    %% Styling
    classDef startEnd fill:#4caf50,color:#fff
    classDef process fill:#2196f3,color:#fff
    classDef decision fill:#ff9800,color:#fff
    classDef error fill:#f44336,color:#fff

    class START,READY startEnd
    class SETUP_PRIVATE,COLLECT_DATA,CREATE_KAYA,SETUP_API_KEYS,BUILD_RUST,SETUP_DB,START_SERVICES,CONFIGURE_CLAUDE process
    class CHECK_PREREQ,TEST_PRIVATE,VERIFY_SYSTEM decision
    class INSTALL_DEPS,FIX_ISSUES,DEBUG error
```

### Development Workflow

```mermaid
gitgraph
    commit id: "Initial Setup"
    branch feature/new-department
    commit id: "Create department structure"
    commit id: "Implement core logic"
    commit id: "Add tests"
    commit id: "Update documentation"
    checkout main
    merge feature/new-department
    commit id: "Run private directory tests"
    commit id: "Update database schema"
    commit id: "Deploy to cluster"
    branch hotfix/security-update
    commit id: "Security patch"
    checkout main
    merge hotfix/security-update
    commit id: "Backup private data"
```

## 📋 Implementation Checklist for New AI

When taking over this project, a new AI should verify these components exist and understand their purposes:

### ✅ Core Infrastructure
- [ ] **Rust Workspace Configuration** (`Cargo.toml` with workspace members)
- [ ] **Docker Compose Setup** (`docker-compose.yml` with all services)
- [ ] **PostgreSQL + pgvector** (`infrastructure/docker/postgres-pgvector.Dockerfile`)
- [ ] **Database Schema** (`infrastructure/database/*.sql` migration files)
- [ ] **Private Directory System** (`private/` with organizational data)

### ✅ Application Components
- [ ] **Core Library** (`core/src/` with shared utilities)
- [ ] **Orchestrator** (`orchestrator/src/` central coordination)
- [ ] **API Server** (`api-server/src/` HTTP REST interface)
- [ ] **MCP Server** (`mcp-server/src/` Claude Desktop integration)
- [ ] **CLI Tool** (`cli/src/` command-line interface)
- [ ] **LLM Service** (`llm-service/src/` Ollama integration)

### ✅ AI Department Modules
- [ ] **Statistics Department** (`departments/statistics/` FIRE calculations)
- [ ] **Library Department** (`departments/library/` research capabilities)
- [ ] **Kaya Persona System** (Private directory configuration)

### ✅ Deployment & Operations
- [ ] **Setup Scripts** (`scripts/setup-private.sh`, `scripts/run-complete-setup.sh`)
- [ ] **Database Management** (`scripts/database/install.sh`, `backup.sh`, `restore.sh`)
- [ ] **Testing Framework** (`scripts/test/test-private.sh`)
- [ ] **Cluster Deployment** (`infrastructure/helm/` Kubernetes charts)

### ✅ Security & Privacy
- [ ] **Git Exclusion** (`.gitignore` excludes `private/` directory)
- [ ] **File Permissions** (700/600 on private directory and files)
- [ ] **Private Config Module** (`core/src/private_config.rs`)
- [ ] **API Key Management** (`private/configurations/api_keys.toml`)

### ✅ Documentation
- [ ] **Architecture Documentation** (This file)
- [ ] **Setup Instructions** (`README.md` with quick start)
- [ ] **Operations Manual** (`OPERATIONS_MANUAL.md`)
- [ ] **Security Guidelines** (`SECURITY.md`)

## 🎯 Key Success Metrics

The system is considered fully functional when:

1. **Privacy Verified**: Private directory excluded from Git, secure permissions set
2. **Database Operational**: PostgreSQL with pgvector running, schema installed
3. **AI Integration Active**: Ollama serving models, departments responding
4. **MCP Integration Working**: Claude Desktop can access Kaya and FIRE tools
5. **FIRE Calculations Accurate**: Financial projections based on user's private data
6. **Backup System Functional**: Database exports to private directory working
7. **Tests Passing**: All private directory validation tests successful

## 🔄 Continuous Development Guidelines

### Adding New AI Departments
1. Create new directory under `departments/`
2. Implement department trait from `core/src/traits/`
3. Register with orchestrator in `orchestrator/src/department_manager.rs`
4. Add database schema updates if needed
5. Update documentation and tests

### Integrating New LLM Providers
1. Extend `llm-service/src/` with new provider
2. Update configuration in `core/src/config.rs`
3. Add provider-specific caching strategies
4. Test with existing department workflows

### Enhancing Kaya Persona
1. Update personality configuration in private directory
2. Extend memory system capabilities
3. Add new specialized knowledge domains
4. Test conversation quality and consistency

### Security Considerations
1. Never commit private directory contents
2. Encrypt API keys and sensitive configuration
3. Regular security audits of file permissions
4. Implement audit logging for sensitive operations

---

This architecture documentation provides comprehensive context for any AI system to understand, maintain, and extend the Agentic Rust financial AI assistant. The modular design, clear separation of concerns, and robust privacy framework ensure sustainable development while protecting user data.
