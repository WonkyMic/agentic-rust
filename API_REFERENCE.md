# 🔌 Complete API & Integration Reference

> **Comprehensive API reference for all interfaces, endpoints, and integration methods in the Agentic Financial AI system.**

## 📡 API Overview

The Agentic Rust system provides multiple API interfaces for different use cases:

1. **HTTP REST API** - Web service interface for external applications
2. **Model Context Protocol (MCP)** - Claude Desktop integration
3. **CLI Interface** - Command-line tool for direct system interaction
4. **Internal Department APIs** - Inter-service communication

This consolidated reference covers all API endpoints, integration methods, and usage examples for complete system interaction.

## 🌐 HTTP REST API

### Base Configuration

```yaml
Base URL: http://localhost:8080
Content-Type: application/json
Authentication: API Key (Header: X-API-Key)
Rate Limiting: 100 requests/minute per API key
```

### Core Endpoints

#### Health & Status

```http
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "timestamp": "2025-01-15T10:30:00Z",
  "services": {
    "database": "connected",
    "llm_service": "available",
    "departments": ["statistics", "research", "operations", "archive"]
  },
  "system_info": {
    "version": "1.0.0",
    "deployment": "single_host",
    "uptime_seconds": 3600
  }
}
```

#### System Information

```http
GET /info
```

**Response:**
```json
{
  "name": "Agentic Financial AI",
  "version": "1.0.0",
  "build_info": {
    "rust_version": "1.70.0",
    "build_date": "2025-01-15T10:00:00Z",
    "git_hash": "abc123def456"
  },
  "capabilities": {
    "departments": ["statistics", "research", "operations", "archive"],
    "personas": ["kaya"],
    "integrations": ["ollama", "claude_desktop", "postgresql"]
}
```

### 🔥 FIRE Financial Management

#### Current FIRE Status
```http
GET /api/fire/status
```

**Response:**
```json
{
  "fire_progress": {
    "current_net_worth": 420000,
    "fire_number": 2100000,
    "progress_percentage": 20.0,
    "years_to_fire": 12.5,
    "monthly_savings_required": 7000,
    "current_monthly_savings": 5500
  },
  "analysis": {
    "status": "behind_target",
    "recommendations": [
      "Increase monthly savings by $800 to get back on track",
      "Consider reducing discretionary spending by 15%"
    ],
    "risk_factors": ["Economic recession", "Healthcare costs"]
  }
}
```

#### Calculate FIRE Projections
```http
POST /api/fire/calculate
```

**Request Body:**
```json
{
  "annual_expenses": 42000,
  "current_savings": 125000, 
  "monthly_savings": 4200,
  "expected_return": 0.065,
  "inflation_rate": 0.025
}
```

**Response:**
```json
{
  "projections": {
    "fire_number": 1050000,
    "years_to_fire": 11.8,
    "monthly_savings_required": 3950,
    "surplus_deficit": 250
  },
  "scenarios": {
    "conservative": {"years": 14.2, "return": 0.04},
    "optimistic": {"years": 9.7, "return": 0.08},
    "realistic": {"years": 11.8, "return": 0.065}
  }
}
```

#### Get Timeline Projections
```http
GET /api/fire/projections?years=10
```

**Response:**
```json
{
  "timeline": [
    {"year": 2025, "net_worth": 445000, "fire_progress": 21.2},
    {"year": 2026, "net_worth": 518000, "fire_progress": 24.7},
    {"year": 2030, "net_worth": 980000, "fire_progress": 46.7},
    {"year": 2037, "net_worth": 2100000, "fire_progress": 100.0}
  ]
}
```

### 🏢 Department Management & Routing

#### List All Departments
```http
GET /api/departments
```

**Response:**
```json
{
  "departments": [
    {
      "name": "library",
      "type": "knowledge_management",
      "status": "active",
      "capabilities": [
        "document_storage",
        "vector_search", 
        "web_scraping",
        "content_processing"
      ]
    },
    {
      "name": "statistics",
      "type": "data_analysis", 
      "status": "learning",
      "capabilities": [
        "fire_analysis",
        "portfolio_tracking",
        "expense_analysis"
      ]
    }
  ]
}
```

#### Department Status
```http
GET /api/departments/{department_name}/status
```

**Response:**
```json
{
  "department": "library",
  "status": "active",
  "performance": {
    "queries_processed": 1247,
    "average_response_time": 45,
    "success_rate": 0.97
  },
  "resources": {
    "documents": 342,
    "embeddings": 1890,
    "storage_used": "2.1GB"
  }
}
```

#### Query Specific Department
```http
POST /api/departments/{department_name}/query
```

**Request Body:**
```json
{
  "query": "Find articles about retirement planning strategies",
  "parameters": {
    "limit": 10,
    "similarity_threshold": 0.7,
    "document_types": ["article", "book"]
  }
}
```

**Response:**
```json
{
  "results": [
    {
      "document_id": "doc_123",
      "title": "The 4% Rule Revisited",
      "similarity": 0.89,
      "excerpt": "Modern retirement planning requires...",
      "source": "https://example.com/retirement"
    }
  ],
  "metadata": {
    "total_matches": 15,
    "processing_time": "125ms"
  }
}
```

### Conversation Management

#### Start New Conversation

```http
POST /conversations
```

**Request Body:**
```json
{
  "title": "Investment Portfolio Review",
  "initial_message": "Help me analyze my current investment allocation",
  "context": {
    "department_preference": "research",
    "persona": "kaya",
    "privacy_mode": true
  }
}
```

**Response:**
```json
{
  "conversation_id": "uuid-5678-9abc-def0",
  "title": "Investment Portfolio Review",
  "created_at": "2025-08-06T14:20:00Z",
  "status": "active",
  "participants": ["user", "kaya", "research_dept"]
}
```

#### Send Message

```http
POST /conversations/{conversation_id}/messages
```

**Request Body:**
```json
{
  "content": "Should I rebalance my portfolio given the current market conditions?",
  "metadata": {
    "department_hint": "research",
    "use_private_context": true
  }
}
```

**Response:**
```json
{
  "message_id": "msg-uuid-wxyz",
  "conversation_id": "uuid-5678-9abc-def0",
  "response": {
    "content": "Based on your current allocation and market conditions, I recommend a moderate rebalancing...",
    "department": "research",
    "persona": "kaya",
    "processing_time_ms": 1850,
    "confidence_score": 0.87
  },
  "metadata": {
    "portfolio_analysis": {
      "current_allocation": {"stocks": 0.68, "bonds": 0.22, "cash": 0.10},
      "recommended_allocation": {"stocks": 0.70, "bonds": 0.25, "cash": 0.05},
      "rebalancing_needed": 156000
    }
  }
}
```

#### Get Conversation History

```http
GET /conversations/{conversation_id}/messages?limit=50&offset=0
```

**Response:**
```json
{
  "conversation_id": "uuid-1234-5678-9abc",
  "messages": [
    {
      "id": "msg-uuid-1",
      "role": "user",
      "content": "Should I rebalance my portfolio given the current market conditions?",
      "timestamp": "2025-08-06T14:20:00Z"
    },
    {
      "id": "msg-uuid-2",
      "role": "assistant",
      "content": "Based on your investment profile and current allocation...",
      "timestamp": "2025-08-06T14:20:02Z",
      "metadata": {
        "department": "research",
        "persona": "kaya"
      }
    }
  ],
  "pagination": {
    "total": 25,
    "limit": 50,
    "offset": 0,
    "has_more": false
  }
}
```

### FIRE Calculations

#### Get FIRE Status

```http
GET /fire/status
```

**Headers:**
```
X-API-Key: your-api-key
X-Use-Private-Data: true
```

**Response:**
```json
{
  "fire_status": {
    "target_amount": 2100000,
    "current_net_worth": 445000,
    "progress_percentage": 21.19,
    "monthly_savings": 4800,
    "annual_expenses": 42000,
    "savings_rate": 0.51,
    "years_to_fire": 12.3,
    "projected_fire_date": "2037-04-15"
  },
  "milestones": {
    "next_milestone": {
      "description": "25% of FIRE target",
      "target_amount": 525000,
      "amount_needed": 80000,
      "estimated_date": "2026-12-15"
    },
    "major_milestones": [
      {
        "percentage": 50,
        "target_amount": 1050000,
        "estimated_date": "2031-06-15"
      },
      {
        "percentage": 75,
        "target_amount": 1575000,
        "estimated_date": "2034-08-15"
      }
    ]
  },
  "recommendations": [
    "Consider increasing monthly savings by $200 to reach FIRE 8 months earlier",
    "Review investment allocation - current 68/22/10 split could be more aggressive for your timeline"
  ]
}
```

#### Update FIRE Goals

```http
PUT /fire/goals
```

**Request Body:**
```json
{
  "target_amount": 2250000,
  "target_age": 48,
  "annual_expenses": 45000,
  "monthly_savings": 5200,
  "investment_strategy": {
    "stocks": 0.72,
    "bonds": 0.18,
    "real_estate": 0.07,
    "cash": 0.03
  }
}
```

**Response:**
```json
{
  "updated_at": "2025-08-06T14:30:00Z",
  "fire_goals": {
    "target_amount": 2250000,
    "target_age": 48,
    "annual_expenses": 45000,
    "monthly_savings": 5200,
    "years_to_fire": 11.2,
    "projected_fire_date": "2036-10-15"
  },
  "impact_analysis": {
    "previous_fire_date": "2037-04-15",
    "time_saved_months": 6,
    "additional_monthly_commitment": 400
  }
}
```

### Department Interactions

#### Statistics Department

```http
POST /departments/statistics/analyze
```

**Request Body:**
```json
{
  "analysis_type": "fire_projection",
  "parameters": {
    "scenario": "optimistic",
    "market_conditions": "bull_market",
    "salary_growth_rate": 0.03,
    "inflation_rate": 0.025
  },
  "use_private_data": true
}
```

**Response:**
```json
{
  "analysis_id": "analysis-uuid-xyz",
  "analysis_type": "fire_projection",
  "results": {
    "base_scenario": {
      "fire_date": "2037-04-15",
      "final_net_worth": 2100000
    },
    "optimistic_scenario": {
      "fire_date": "2034-12-15",
      "final_net_worth": 2350000,
      "probability": 0.58
    },
    "pessimistic_scenario": {
      "fire_date": "2040-08-15",
      "final_net_worth": 1950000,
      "probability": 0.31
    }
  },
  "methodology": "Monte Carlo simulation with 10,000 iterations",
  "confidence_interval": "80%",
  "generated_at": "2025-01-15T10:30:00Z"
}
```

#### Research Department

```http
POST /departments/research/query
```

**Request Body:**
```json
{
  "query": "Index fund strategies for early retirement planning",
  "research_type": "investment_strategy",
  "depth": "comprehensive",
  "sources": ["academic", "industry_reports", "expert_opinions"]
}
```

**Response:**
```json
{
  "research_id": "research-uuid-def",
  "query": "Index fund strategies for early retirement planning",
  "findings": [
    {
      "strategy": "Three-Fund Portfolio",
      "description": "Simple diversification using total stock, international, and bond index funds",
      "effectiveness_score": 0.82,
      "implementation_difficulty": "low",
      "sources": ["bogleheads_guide", "academic_study_2023"]
    },
    {
      "strategy": "Target Date Fund Laddering",
      "description": "Using multiple target date funds for glide path customization",
      "effectiveness_score": 0.75,
      "implementation_difficulty": "medium",
      "sources": ["morningstar_analysis", "retirement_advisor_survey"]
    }
  ],
  "summary": "Index fund strategies provide low-cost, diversified exposure suitable for FIRE plans...",
  "confidence_score": 0.91,
  "research_date": "2025-08-06T14:30:00Z"
}
```

### Kaya Persona Interface

#### Ask Kaya

```http
POST /kaya/ask
```

**Request Body:**
```json
{
  "question": "Should I prioritize maxing out my 401k or investing in a taxable account?",
  "context": {
    "conversation_id": "uuid-5678-9abc-def0",
    "urgency": "low",
    "decision_timeline": "6_months"
  }
}
```

**Response:**
```json
{
  "response": {
    "advice": "Given your current tax situation and FIRE timeline, I'd prioritize the 401k up to the match, then focus on taxable accounts...",
    "reasoning": [
      "Your current tax bracket of 24% makes 401k contributions valuable",
      "You're in the accumulation phase where tax-deferred growth helps",
      "Early retirement means you'll need accessible funds before 59.5"
    ],
    "specific_recommendations": [
      "Contribute to 401k up to employer match",
      "Max out Roth IRA ($6,500 annually)",
      "Remaining savings go to taxable index funds"
    ]
  },
  "personality_traits_used": ["practical_wisdom", "tax_optimization"],
  "confidence_level": 0.89,
  "follow_up_suggestions": [
    "Would you like me to model the tax implications of different allocation strategies?",
    "Should we review your asset location strategy across account types?"
  ],
  "response_time_ms": 2150
}
```

#### Get Kaya's Memory

```http
GET /kaya/memory?type=significant_decisions&limit=10
```

**Response:**
```json
{
  "memory_entries": [
    {
      "id": "memory-uuid-123",
      "type": "significant_decision",
      "content": "User decided to prioritize 401k contributions up to match, then taxable investing",
      "context": {
        "decision_date": "2025-08-06",
        "outcome_tracking": true,
        "review_date": "2026-02-06"
      },
      "confidence_score": 0.89,
      "last_updated": "2025-08-06T14:30:00Z"
    }
  ],
  "memory_summary": {
    "total_entries": 28,
    "relationship_duration_months": 4,
    "interaction_frequency": "bi-weekly",
    "primary_focus_areas": ["investment_strategy", "tax_optimization", "early_retirement"]
  }
}
```

## 🤖 Model Context Protocol (MCP) API

### MCP Server Configuration

The MCP server provides tools for Claude Desktop integration:

```json
{
  "mcpServers": {
    "agentic-financial-ai": {
      "command": "/path/to/agentic-mcp-server",
      "args": [],
      "env": {
        "RUST_LOG": "agentic_mcp_server=info",
        "PRIVATE_CONFIG_PATH": "/path/to/private"
      }
    }
  }
}
```

### Available MCP Tools

#### ask_kaya Tool

```json
{
  "name": "ask_kaya",
  "description": "Strategic consultation with Kaya using private context",
  "inputSchema": {
    "type": "object",
    "properties": {
      "question": {
        "type": "string",
        "description": "Your question or situation for strategic advice"
      },
      "context": {
        "type": "object",
        "properties": {
          "urgency": {
            "type": "string",
            "enum": ["low", "medium", "high", "urgent"]
          },
          "decision_timeline": {
            "type": "string",
            "description": "When you need to make this decision"
          }
        }
      }
    },
    "required": ["question"]
  }
}
```

**Example Usage in Claude:**
```
Use ask_kaya tool with:
- question: "I'm considering switching to a lower-stress job that pays 20% less but offers better work-life balance. How should I evaluate this decision for my early retirement plans?"
- context: {"urgency": "medium", "decision_timeline": "3_months"}
```

#### fire_status Tool

```json
{
  "name": "fire_status",
  "description": "Get detailed FIRE calculation using private financial profile",
  "inputSchema": {
    "type": "object",
    "properties": {
      "include_projections": {
        "type": "boolean",
        "description": "Include scenario-based projections"
      },
      "scenario": {
        "type": "string",
        "enum": ["conservative", "moderate", "optimistic"],
        "description": "Market scenario for projections"
      }
    }
  }
}
```

#### chat Tool

```json
{
  "name": "chat",
  "description": "Chat with AI departments using private organizational context",
  "inputSchema": {
    "type": "object",
    "properties": {
      "message": {
        "type": "string",
        "description": "Your message to the AI departments"
      },
      "department": {
        "type": "string",
        "enum": ["statistics", "research", "operations", "archive", "auto"],
        "description": "Specific department or auto-routing"
      },
      "use_private_context": {
        "type": "boolean",
        "description": "Include private organizational data in context"
      }
    },
    "required": ["message"]
  }
}
```

## 💻 CLI Interface

### Command Structure

```bash
agentic-cli [GLOBAL_OPTIONS] <COMMAND> [COMMAND_OPTIONS]
```

### Global Options

```bash
--config-path <PATH>     # Custom configuration file path
--private-path <PATH>    # Private directory path
--verbose                # Enable verbose logging
--format <json|table>    # Output format
--no-color              # Disable colored output
```

### Core Commands

#### Conversation Management

```bash
# Start a new conversation
agentic-cli conversation start --title "Investment Strategy Review" --persona kaya

# Send a message
agentic-cli conversation send <conversation-id> "How should I rebalance my portfolio?"

# List conversations
agentic-cli conversation list --limit 10 --format table

# Get conversation history
agentic-cli conversation history <conversation-id> --limit 20
```

#### FIRE Management

```bash
# Get current FIRE status
agentic-cli fire status --include-projections

# Update FIRE goals
agentic-cli fire update-goals \
  --target-amount 2250000 \
  --target-age 48 \
  --monthly-savings 5200

# Run FIRE scenarios
agentic-cli fire scenario --type optimistic --market bull
```

#### Department Interactions

```bash
# Query statistics department
agentic-cli dept statistics \
  --analysis fire_projection \
  --scenario optimistic

# Research query
agentic-cli dept research \
  --query "index fund allocation strategies" \
  --depth comprehensive

# Operations task
agentic-cli dept operations \
  --task "setup_automatic_investments" \
  --params '{"amount": 2500, "frequency": "monthly"}'
```

#### Kaya Persona

```bash
# Ask Kaya for advice
agentic-cli kaya ask "Should I consider a Roth conversion in my current tax bracket?"

# View Kaya's memory
agentic-cli kaya memory --type significant_decisions --limit 5

# Update Kaya's personality
agentic-cli kaya personality update --trait analytical_rigor --level 0.95
```

#### System Management

```bash
# Check system health
agentic-cli system health

# View system information
agentic-cli system info

# Backup private data
agentic-cli system backup --destination ./backup-2025-08-06

# Restore from backup
agentic-cli system restore --source ./backup-2025-08-06
```

## 🔒 Authentication & Security

### API Key Management

API keys are stored in the private configuration:

```toml
# private/configurations/api_keys.toml
[authentication]
api_keys = [
  {
    name = "primary_key",
    key = "ak_2468135790fedcba",
    permissions = ["read", "write", "admin"],
    created_at = "2025-08-06T09:00:00Z",
    expires_at = "2026-08-06T09:00:00Z"
  }
]
```

### Rate Limiting

```yaml
Rate Limits:
  - Free Tier: 100 requests/hour
  - API Key: 1000 requests/hour
  - Admin Key: 10000 requests/hour

Burst Limits:
  - Short burst: 10 requests/minute
  - Extended: 100 requests/hour
```

### Security Headers

All API responses include security headers:

```http
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
X-XSS-Protection: 1; mode=block
Strict-Transport-Security: max-age=31536000; includeSubDomains
Content-Security-Policy: default-src 'self'
```

## 📊 Response Formats & Error Handling

### Standard Response Structure

```json
{
  "success": true,
  "data": {
    // Response payload
  },
  "metadata": {
    "request_id": "req-uuid-def789",
    "processing_time_ms": 320,
    "timestamp": "2025-08-06T14:45:00Z",
    "version": "1.0.0"
  }
}
```

### Error Response Structure

```json
{
  "success": false,
  "error": {
    "code": "FIRE_CALCULATION_ERROR",
    "message": "Unable to calculate portfolio projection: insufficient data",
    "details": {
      "missing_fields": ["risk_tolerance", "investment_timeline"],
      "suggestion": "Please update your investor profile with complete risk assessment information"
    }
  },
  "metadata": {
    "request_id": "req-uuid-def789",
    "timestamp": "2025-08-06T14:45:00Z"
  }
}
```

### HTTP Status Codes

```yaml
200 OK: Successful request
201 Created: Resource created successfully
400 Bad Request: Invalid request parameters
401 Unauthorized: Missing or invalid API key
403 Forbidden: Insufficient permissions
404 Not Found: Resource not found
429 Too Many Requests: Rate limit exceeded
500 Internal Server Error: Server error
503 Service Unavailable: Service temporarily unavailable
```

### Error Codes

```yaml
Authentication:
  - AUTH_MISSING_API_KEY: API key not provided
  - AUTH_INVALID_API_KEY: API key is invalid or expired
  - AUTH_INSUFFICIENT_PERMISSIONS: API key lacks required permissions

Validation:
  - VALIDATION_MISSING_FIELD: Required field missing
  - VALIDATION_INVALID_FORMAT: Field format is invalid
  - VALIDATION_OUT_OF_RANGE: Value outside acceptable range

Business Logic:
  - FIRE_CALCULATION_ERROR: Error in FIRE calculations
  - DEPARTMENT_UNAVAILABLE: Requested department is unavailable
  - PERSONA_NOT_CONFIGURED: Kaya persona not properly configured

System:
  - DATABASE_CONNECTION_ERROR: Database connection failed
  - LLM_SERVICE_UNAVAILABLE: LLM service is unavailable
  - PRIVATE_DATA_ACCESS_ERROR: Cannot access private configuration
```

## 🧪 Testing & Development

### API Testing

Use the provided test scripts to validate API functionality:

```bash
# Test all endpoints
./scripts/test/test-api.sh

# Test specific department
./scripts/test/test-department.sh statistics

# Test MCP integration
./scripts/test/test-mcp.sh

# Load testing
./scripts/test/load-test.sh --concurrent 10 --duration 60s
```

### Example API Calls

#### Using curl

```bash
# Health check
curl -X GET http://localhost:8080/health

# FIRE status with private data
curl -X GET http://localhost:8080/fire/status \
  -H "X-API-Key: your-api-key" \
  -H "X-Use-Private-Data: true"

# Ask Kaya
curl -X POST http://localhost:8080/kaya/ask \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-api-key" \
  -d '{
    "question": "What should I focus on this quarter for my FIRE goals?",
    "context": {"urgency": "medium"}
  }'
```

#### Using Python

```python
import requests

# Configuration
BASE_URL = "http://localhost:8080"
API_KEY = "your-api-key"

headers = {
    "X-API-Key": API_KEY,
    "Content-Type": "application/json"
}

# Get FIRE status
response = requests.get(
    f"{BASE_URL}/fire/status",
    headers={**headers, "X-Use-Private-Data": "true"}
)

fire_data = response.json()
print(f"Investment Progress: {fire_data['data']['fire_status']['progress_percentage']:.1f}%")
```

This comprehensive API documentation provides complete interface specifications for all system components, enabling any AI or developer to understand and interact with the Agentic Financial AI system effectively.
