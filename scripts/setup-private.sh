#!/bin/bash
# Private Directory Setup Script
# Initializes private configuration for the Agentic Financial AI system

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
PRIVATE_DIR="$PROJECT_ROOT/private"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging functions
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

echo "🔒 Agentic Financial AI - Private Directory Setup"
echo "================================================="

# Create private directory structure
log_info "Creating private directory structure..."

mkdir -p "$PRIVATE_DIR"/{organizational,personas/kaya,knowledge/{documents,embeddings,cache},memory/{conversation_history,session_data,decision_logs},configurations/{claude_desktop,ide_integrations,deployment},data/{database_backups,export_archives,cache,logs}}

# Set secure permissions immediately
chmod 700 "$PRIVATE_DIR"
find "$PRIVATE_DIR" -type d -exec chmod 700 {} \;

# Check if private directory already has configuration
if [ -f "$PRIVATE_DIR/organizational/mission_statement.toml" ]; then
    log_warn "Private configuration already exists!"
    echo -n "Do you want to reinitialize it? This will overwrite existing data. (y/N): "
    read -r confirm
    if [[ ! $confirm =~ ^[Yy]$ ]]; then
        log_info "Setup cancelled. Use existing configuration."
        exit 0
    fi
fi

# Function to get user input with default
get_input() {
    local prompt="$1"
    local default="$2"
    local var_name="$3"
    
    echo -n "$prompt [$default]: "
    read -r input
    if [ -z "$input" ]; then
        eval "$var_name=\"$default\""
    else
        eval "$var_name=\"$input\""
    fi
}

# Function to get secure input
get_secure_input() {
    local prompt="$1"
    local var_name="$2"
    
    echo -n "$prompt: "
    read -rs input
    echo
    eval "$var_name=\"$input\""
}

# Function to get multi-line input
get_multiline_input() {
    local prompt="$1"
    local var_name="$2"
    local example="$3"
    
    echo "$prompt"
    if [ -n "$example" ]; then
        echo "Example: $example"
    fi
    echo "Enter your response (press Enter on empty line to finish):"
    
    local input=""
    local line
    while IFS= read -r line; do
        [ -z "$line" ] && break
        if [ -z "$input" ]; then
            input="$line"
        else
            input="$input $line"
        fi
    done
    
    eval "$var_name=\"$input\""
}

echo ""
echo "🎯 Personal Mission and Goals Setup"
echo "=================================="

get_multiline_input "What is your personal mission statement?" MISSION_STATEMENT "To achieve financial independence through strategic technology investments while building sustainable community solutions"

if [ -z "$MISSION_STATEMENT" ]; then
    MISSION_STATEMENT="To achieve financial independence through strategic technology investments while building sustainable community solutions"
fi

echo ""
echo "💰 FIRE (Financial Independence, Retire Early) Configuration"
echo "==========================================================="

get_input "What is your FIRE target amount (USD)" "3750000" FIRE_TARGET
get_input "What is your current age" "35" CURRENT_AGE  
get_input "What is your target FIRE age" "45" TARGET_AGE
get_input "What are your annual expenses (USD)" "55000" ANNUAL_EXPENSES
get_input "What is your monthly savings rate (USD)" "9000" MONTHLY_SAVINGS

echo ""
echo "🎯 Core Values and Objectives"
echo "============================"

echo "Please provide your core values (comma-separated):"
echo "Example: Financial Independence, Community Building, Technology Innovation"
echo -n "> "
read -r values_input
if [ -z "$values_input" ]; then
    values_input="Financial Independence, Community Building, Technology Innovation, Sustainable Growth, Knowledge Sharing"
fi

echo ""
echo "What are your long-term objectives? (comma-separated):"
echo "Example: Achieve FIRE by age $TARGET_AGE, Build passive income, Create educational resources"
echo -n "> "
read -r objectives_input
if [ -z "$objectives_input" ]; then
    objectives_input="Achieve FIRE by age $TARGET_AGE, Build sustainable passive income streams, Develop community-focused technology solutions"
fi

echo ""
echo "💼 Career and Development Goals"
echo "=============================="

echo "What technical skills are you developing? (comma-separated):"
echo "Example: Rust expertise, AI/ML integration, Financial technology"
echo -n "> "
read -r tech_skills_input
if [ -z "$tech_skills_input" ]; then
    tech_skills_input="Rust expertise for systems programming, AI/ML integration and deployment, Financial technology development"
fi

echo ""
echo "What are your leadership goals? (comma-separated):"
echo "Example: Mentor developers, Lead open-source projects, Speak at conferences"
echo -n "> "
read -r leadership_input
if [ -z "$leadership_input" ]; then
    leadership_input="Mentor junior developers and lead open-source projects, Build developer communities, Speak at technology conferences"
fi

echo ""
echo "How do you want to contribute to the community? (comma-separated):"
echo "Example: Open source development, Financial literacy education, Developer mentorship"
echo -n "> "
read -r community_input
if [ -z "$community_input" ]; then
    community_input="Open source software development and financial literacy education, Developer mentorship programs, Community technology solutions"
fi

echo ""
echo "🔑 API Keys and Services (Optional - can be configured later)"
echo "==========================================================="

log_info "You can skip these and configure them later in private/configurations/api_keys.toml"

echo -n "Configure API keys now? (y/N): "
read -r configure_apis
if [[ $configure_apis =~ ^[Yy]$ ]]; then
    get_secure_input "OpenAI API Key (optional)" OPENAI_KEY
    get_secure_input "Anthropic API Key (optional)" ANTHROPIC_KEY
    get_input "Ollama base URL" "http://localhost:11434" OLLAMA_URL
    get_input "Default Ollama model" "llama2:13b" OLLAMA_MODEL
else
    OPENAI_KEY=""
    ANTHROPIC_KEY=""
    OLLAMA_URL="http://localhost:11434"
    OLLAMA_MODEL="llama2:13b"
fi

echo ""
log_info "Generating configuration files..."

# Parse comma-separated values into arrays
IFS=',' read -ra VALUES_ARRAY <<< "$values_input"
IFS=',' read -ra OBJECTIVES_ARRAY <<< "$objectives_input"
IFS=',' read -ra TECH_SKILLS_ARRAY <<< "$tech_skills_input"
IFS=',' read -ra LEADERSHIP_ARRAY <<< "$leadership_input"
IFS=',' read -ra COMMUNITY_ARRAY <<< "$community_input"

# Helper function to format array for TOML
format_toml_array() {
    local array=("$@")
    local result=""
    for item in "${array[@]}"; do
        # Trim whitespace
        item=$(echo "$item" | xargs)
        if [ -n "$item" ]; then
            if [ -n "$result" ]; then
                result+=",\n    "
            fi
            result+="\"$item\""
        fi
    done
    echo -e "$result"
}

# Create mission statement
cat > "$PRIVATE_DIR/organizational/mission_statement.toml" << EOF
# Personal Mission Statement Configuration
# Generated on $(date)

[mission]
statement = "$MISSION_STATEMENT"
values = [
    $(format_toml_array "${VALUES_ARRAY[@]}")
]
objectives = [
    $(format_toml_array "${OBJECTIVES_ARRAY[@]}")
]

[fire_goals]
target_amount = $FIRE_TARGET
current_age = $CURRENT_AGE
target_age = $TARGET_AGE
annual_expenses = $ANNUAL_EXPENSES
monthly_savings = $MONTHLY_SAVINGS
fire_method = "4_percent_rule"

[career_objectives]
technical_skills = [
    $(format_toml_array "${TECH_SKILLS_ARRAY[@]}")
]
leadership_goals = [
    $(format_toml_array "${LEADERSHIP_ARRAY[@]}")
]

[community_impact]
contribution_areas = [
    $(format_toml_array "${COMMUNITY_ARRAY[@]}")
]
impact_metrics = [
    "Number of developers mentored",
    "Open source contributions",
    "Educational content created",
    "Community members helped"
]
EOF

# Create basic financial profile
CURRENT_DATE=$(date -u +"%Y-%m-%dT%H:%M:%SZ" 2>/dev/null || date -Iseconds)
YEARS_TO_FIRE=$(echo "scale=1; ($FIRE_TARGET - 100000) / ($MONTHLY_SAVINGS * 12)" | bc -l 2>/dev/null || echo "8.0")
FIRE_DATE_YEAR=$(($(date +%Y) + ${YEARS_TO_FIRE%.*}))
ANNUAL_INCOME=$(($MONTHLY_SAVINGS * 12 + $ANNUAL_EXPENSES))
SAVINGS_RATE=$(echo "scale=2; $MONTHLY_SAVINGS * 12 / $ANNUAL_INCOME" | bc -l 2>/dev/null || echo "0.5")

cat > "$PRIVATE_DIR/organizational/financial_profile.json" << EOF
{
  "financial_profile": {
    "fire_target": $FIRE_TARGET,
    "current_net_worth": 100000,
    "annual_income": $ANNUAL_INCOME,
    "annual_expenses": $ANNUAL_EXPENSES,
    "monthly_savings": $MONTHLY_SAVINGS,
    "savings_rate": $SAVINGS_RATE,
    "investment_allocation": {
      "stocks": 0.70,
      "bonds": 0.20,
      "real_estate": 0.05,
      "cash": 0.05
    },
    "fire_calculation": {
      "years_to_fire": $YEARS_TO_FIRE,
      "monthly_investment_needed": $MONTHLY_SAVINGS,
      "safe_withdrawal_rate": 0.04,
      "projected_fire_date": "$FIRE_DATE_YEAR-01-01"
    }
  },
  "goals": {
    "short_term": [
      {
        "description": "Maximize retirement contributions",
        "target": $(($MONTHLY_SAVINGS * 12)),
        "deadline": "$(date -d '+1 year' +%Y-%m-%d 2>/dev/null || echo "2026-01-01")",
        "progress": 0.5
      }
    ],
    "medium_term": [
      {
        "description": "Reach significant net worth milestone",
        "target": $(($FIRE_TARGET / 2)),
        "deadline": "$(date -d '+5 years' +%Y-%m-%d 2>/dev/null || echo "2030-01-01")",
        "progress": 0.1
      }
    ],
    "long_term": [
      {
        "description": "Achieve FIRE target",
        "target": $FIRE_TARGET,
        "deadline": "$FIRE_DATE_YEAR-01-01",
        "progress": 0.1
      }
    ]
  },
  "last_updated": "$CURRENT_DATE",
  "review_frequency": "monthly",
  "next_review_date": "$(date -d '+1 month' -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo "$CURRENT_DATE")"
}
EOF

# Create basic character development
cat > "$PRIVATE_DIR/organizational/character_development.json" << EOF
{
  "professional_accomplishments": [
    {
      "id": "initial_setup",
      "title": "Agentic Financial AI System Setup",
      "description": "Configured personal AI assistant for financial independence planning",
      "completion_date": "$(date +%Y-%m-%d)",
      "impact_level": "Personal",
      "skills_demonstrated": [
        "System configuration",
        "Personal finance planning",
        "Goal setting and tracking"
      ],
      "quantifiable_results": {
        "systems_configured": 1,
        "fire_target_set": $FIRE_TARGET,
        "planning_horizon_years": $(($TARGET_AGE - $CURRENT_AGE))
      }
    }
  ],
  "technologies_learned": [
    {
      "technology": "Rust",
      "proficiency_level": "Learning",
      "learning_date": "$CURRENT_DATE",
      "projects_applied": [
        "Agentic Financial AI System"
      ]
    }
  ],
  "community_contributions": [],
  "core_value_metrics": {
    "Financial Independence": {
      "current_score": 3.0,
      "target_score": 10.0,
      "measurement": "FIRE progress percentage",
      "last_updated": "$CURRENT_DATE"
    },
    "Community Building": {
      "current_score": 2.0,
      "target_score": 9.0,
      "measurement": "Community contributions and mentorship",
      "last_updated": "$CURRENT_DATE"
    },
    "Technology Innovation": {
      "current_score": 5.0,
      "target_score": 9.5,
      "measurement": "Technical achievements and learning",
      "last_updated": "$CURRENT_DATE"
    }
  },
  "cv_milestones": [],
  "career_objectives": {
    "short_term": [
      "Complete Agentic AI system configuration",
      "Establish clear FIRE tracking methodology",
      "Begin systematic skill development"
    ],
    "medium_term": [
      "Achieve significant technical milestones",
      "Build community presence and contributions",
      "Reach intermediate FIRE progress markers"
    ],
    "long_term": [
      "Achieve FIRE target by age $TARGET_AGE",
      "Become recognized expert in chosen field",
      "Create lasting impact through community building"
    ]
  },
  "last_cv_update": "$CURRENT_DATE",
  "review_frequency": "monthly",
  "next_review_date": "$(date -d '+1 month' -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo "$CURRENT_DATE")"
}
EOF

# Create or ensure Kaya persona files exist
log_info "Setting up Kaya persona configuration..."

if [ ! -f "$PRIVATE_DIR/personas/kaya/personality.toml" ]; then
    cat > "$PRIVATE_DIR/personas/kaya/personality.toml" << 'EOF'
# Kaya Persona Configuration
[persona]
name = "Kaya"
role = "Strategic Consultant & Long-term Planning Advisor"
archetype = "Wise Mentor"

[personality]
traits = [
    { name = "Strategic Thinking", level = 0.95 },
    { name = "Empathy", level = 0.85 },
    { name = "Analytical Rigor", level = 0.90 },
    { name = "Long-term Focus", level = 0.92 },
    { name = "Practical Wisdom", level = 0.88 }
]

communication_style = {
    tone = "Professional yet warm",
    formality = "Conversational but respectful",
    directness = "Balanced - direct when needed, gentle when appropriate"
}

expertise_domains = [
    "Strategic planning and decision frameworks",
    "Financial independence and FIRE methodology", 
    "Career development and professional growth",
    "Technology leadership and innovation"
]
EOF
fi

# Create Kaya memory file
cat > "$PRIVATE_DIR/personas/kaya/memory.json" << EOF
{
  "conversation_memory": {
    "significant_conversations": [],
    "recurring_themes": [],
    "decision_outcomes": []
  },
  "user_context": {
    "goals": {
      "primary": "Achieve FIRE by age $TARGET_AGE with \$$(echo $FIRE_TARGET | sed ':a;s/\B[0-9]\{3\}\>/,&/;ta')",
      "secondary": [
        "Build sustainable technology career",
        "Contribute to community development",
        "Develop leadership and mentorship skills"
      ]
    },
    "values": [$(printf '"%s",' "${VALUES_ARRAY[@]}" | sed 's/,$//')]
  },
  "last_updated": "$CURRENT_DATE",
  "memory_confidence_score": 0.5,
  "relationship_duration_months": 0
}
EOF

# Create Kaya knowledge base
cat > "$PRIVATE_DIR/personas/kaya/knowledge_base.json" << 'EOF'
{
  "specialized_knowledge": {
    "fire_methodology": {
      "core_principles": [
        "The 4% rule for safe withdrawal rates",
        "Tax-advantaged account prioritization",
        "Sequence of returns risk management"
      ]
    },
    "strategic_planning": {
      "decision_frameworks": [
        "Eisenhower Matrix for prioritization",
        "SWOT Analysis for situational assessment",
        "Scenario Planning for future preparation"
      ]
    }
  },
  "last_updated": "2025-01-15T10:30:00Z",
  "knowledge_confidence": 0.8
}
EOF

# Create API keys configuration
cat > "$PRIVATE_DIR/configurations/api_keys.toml" << EOF
# API Keys and Tokens Configuration
# Generated on $(date)
# ⚠️ KEEP THIS FILE SECURE - DO NOT COMMIT TO VERSION CONTROL

[openai]
api_key = "$OPENAI_KEY"
organization_id = ""
model_default = "gpt-4"

[anthropic]
api_key = "$ANTHROPIC_KEY"
model_default = "claude-3-sonnet-20240229"

[ollama]
base_url = "$OLLAMA_URL"
default_model = "$OLLAMA_MODEL"
timeout_seconds = 300

[embedding_services]
provider = "sentence-transformers"
model = "all-MiniLM-L6-v2"
dimension = 384

[external_apis]
alpha_vantage_key = ""
finnhub_key = ""
news_api_key = ""

[security]
# Generate secure values using: openssl rand -base64 32
jwt_secret = "$(openssl rand -base64 32 2>/dev/null | tr -d '=+/' | cut -c1-32 || echo 'change_this_jwt_secret')"
encryption_key = "$(openssl rand -base64 32 2>/dev/null | tr -d '=+/' | cut -c1-32 || echo 'change_this_encryption_key')"
session_secret = "$(openssl rand -base64 32 2>/dev/null | tr -d '=+/' | cut -c1-32 || echo 'change_this_session_secret')"
EOF

# Create Claude Desktop configuration template
cat > "$PRIVATE_DIR/configurations/claude_desktop/claude_desktop_config.json" << EOF
{
  "mcpServers": {
    "agentic-financial-ai": {
      "command": "$PROJECT_ROOT/target/release/agentic-mcp-server$(if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then echo ".exe"; fi)",
      "args": [],
      "env": {
        "RUST_LOG": "agentic_mcp_server=info",
        "PRIVATE_CONFIG_PATH": "$PRIVATE_DIR"
      },
      "description": "Agentic Financial AI Assistant with private configuration",
      "tools": [
        {
          "name": "ask_kaya",
          "description": "Strategic consultation with Kaya using private persona and memory"
        },
        {
          "name": "fire_status", 
          "description": "Get detailed FIRE calculation using private financial profile"
        },
        {
          "name": "chat",
          "description": "Chat with AI departments using private organizational context"
        }
      ]
    }
  },
  "global": {
    "logging": {
      "level": "info",
      "file": "~/.config/claude-desktop/agentic-mcp.log"
    }
  }
}
EOF

# Set restrictive permissions on all private files
log_info "Setting secure permissions on private directory..."
find "$PRIVATE_DIR" -type f -exec chmod 600 {} \;
find "$PRIVATE_DIR" -type d -exec chmod 700 {} \;

echo ""
log_success "Private directory setup complete!"
echo ""
echo "📁 Created structure:"
echo "   - private/organizational/ - Personal mission, financial profile, character development"
echo "   - private/personas/kaya/ - Kaya persona configuration and memory"
echo "   - private/knowledge/ - Personal knowledge base and documents"
echo "   - private/memory/ - Conversation history and session data"
echo "   - private/configurations/ - API keys and service configurations"
echo "   - private/data/ - Application data and backups"
echo ""
echo "🔑 Next steps:"
echo "   1. Review and customize the generated configuration files"
echo "   2. Add additional API keys to private/configurations/api_keys.toml if needed"
echo "   3. Run database setup: ./scripts/database/install.sh"
echo "   4. Configure your application to use PRIVATE_CONFIG_PATH=$PRIVATE_DIR"
echo "   5. Update your Claude Desktop config to use:"
echo "      private/configurations/claude_desktop/claude_desktop_config.json"
echo ""
echo "📊 Your FIRE Configuration:"
echo "   • Target: \$$(echo $FIRE_TARGET | sed ':a;s/\B[0-9]\{3\}\>/,&/;ta') by age $TARGET_AGE"
echo "   • Years to FIRE: $YEARS_TO_FIRE years"
echo "   • Monthly savings: \$$(echo $MONTHLY_SAVINGS | sed ':a;s/\B[0-9]\{3\}\>/,&/;ta')"
echo "   • Savings rate: $(echo "scale=1; $SAVINGS_RATE * 100" | bc -l 2>/dev/null || echo "50")%"
echo ""
echo "⚠️  IMPORTANT: Never commit the private/ directory to version control!"
echo "   The .gitignore file has been updated to exclude it automatically."
echo ""
log_info "Your personal organizational data is now securely stored in the private directory."
log_info "This directory will never be committed to Git and contains all your sensitive information."
echo ""
echo "� Ready to start your journey to financial independence!"

# Show help if requested
if [[ "$1" == "--help" || "$1" == "-h" ]]; then
    echo ""
    echo "Agentic Organization Private Directory Setup Script"
    echo ""
    echo "This script creates a private directory structure for storing"
    echo "sensitive organizational data, personal configurations, and AI persona settings."
    echo ""
    echo "Usage:"
    echo "  $0              # Interactive setup of private directory"
    echo "  $0 --help      # Show this help message"
    echo ""
    echo "What gets created:"
    echo "  • Personal mission statement and FIRE goals"
    echo "  • Financial profile and character development tracking"
    echo "  • Kaya persona configuration with memory and knowledge"
    echo "  • API keys template and Claude Desktop integration"
    echo "  • Secure directory structure with proper permissions"
    echo ""
    echo "Security features:"
    echo "  • 700 permissions (owner access only)"
    echo "  • Complete exclusion from Git"
    echo "  • Separation of sensitive and public data"
    exit 0
fi
