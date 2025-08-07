#!/bin/bash
# Database Installation and Migration Script
# Installs organizational context on fresh database instance

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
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

# Function to check prerequisites
check_prerequisites() {
    log_info "Checking prerequisites..."
    
    # Check if private directory exists
    if [ ! -d "$PRIVATE_DIR" ]; then
        log_error "Private directory not found: $PRIVATE_DIR"
        log_info "Please run './scripts/setup-private.sh' first"
        exit 1
    fi
    
    # Check for required tools
    local tools=("psql" "docker" "jq")
    for tool in "${tools[@]}"; do
        if ! command -v "$tool" >/dev/null 2>&1; then
            log_error "$tool is required but not installed"
            exit 1
        fi
    done
    
    # Check if configuration files exist
    if [ ! -f "$PROJECT_ROOT/.env" ]; then
        log_error ".env file not found. Please run './scripts/setup-config.sh' first"
        exit 1
    fi
    
    log_success "Prerequisites check passed"
}

# Function to load environment variables
load_environment() {
    log_info "Loading environment configuration..."
    
    # Load .env file
    if [ -f "$PROJECT_ROOT/.env" ]; then
        export $(grep -v '^#' "$PROJECT_ROOT/.env" | xargs)
    fi
    
    # Set defaults if not provided
    POSTGRES_HOST=${POSTGRES_HOST:-localhost}
    POSTGRES_PORT=${POSTGRES_PORT:-5432}
    POSTGRES_DB=${POSTGRES_DB:-agentic_org}
    POSTGRES_USER=${POSTGRES_USER:-agentic}
    
    if [ -z "$POSTGRES_PASSWORD" ]; then
        log_error "POSTGRES_PASSWORD not set in environment"
        exit 1
    fi
    
    DATABASE_URL="postgresql://$POSTGRES_USER:$POSTGRES_PASSWORD@$POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
    
    log_success "Environment loaded: $POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
}

# Function to wait for database to be ready
wait_for_database() {
    log_info "Waiting for database to be ready..."
    
    local max_attempts=30
    local attempt=1
    
    while [ $attempt -le $max_attempts ]; do
        if pg_isready -h "$POSTGRES_HOST" -p "$POSTGRES_PORT" -U "$POSTGRES_USER" >/dev/null 2>&1; then
            log_success "Database is ready"
            return 0
        fi
        
        log_info "Attempt $attempt/$max_attempts - Database not ready, waiting 5 seconds..."
        sleep 5
        ((attempt++))
    done
    
    log_error "Database failed to become ready after $max_attempts attempts"
    exit 1
}

# Function to check if database exists and is accessible
check_database_connection() {
    log_info "Testing database connection..."
    
    if psql "$DATABASE_URL" -c "SELECT version();" >/dev/null 2>&1; then
        log_success "Database connection successful"
        return 0
    else
        log_error "Failed to connect to database"
        log_info "Connection string: postgresql://$POSTGRES_USER:***@$POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
        exit 1
    fi
}

# Function to install database schema
install_schema() {
    log_info "Installing database schema..."
    
    local sql_dir="$PROJECT_ROOT/infrastructure/database"
    
    # Execute SQL files in order
    local sql_files=(
        "000_create_user.sh"
        "001_initial_schema.sql"
        "002_enhanced_features.sql" 
        "003_pgvector_workaround.sql"
        "004_pgvector_integration.sql"
    )
    
    for file in "${sql_files[@]}"; do
        local file_path="$sql_dir/$file"
        
        if [ ! -f "$file_path" ]; then
            log_warn "Schema file not found: $file (skipping)"
            continue
        fi
        
        log_info "Executing: $file"
        
        if [[ "$file" == *.sh ]]; then
            # Execute shell script
            bash "$file_path"
        else
            # Execute SQL file
            psql "$DATABASE_URL" -f "$file_path"
        fi
        
        if [ $? -eq 0 ]; then
            log_success "✓ $file executed successfully"
        else
            log_error "✗ Failed to execute $file"
            exit 1
        fi
    done
    
    log_success "Database schema installation complete"
}

# Function to load organizational data
load_organizational_data() {
    log_info "Loading organizational data from private directory..."
    
    # Check if private organizational data exists
    local org_dir="$PRIVATE_DIR/organizational"
    if [ ! -d "$org_dir" ]; then
        log_warn "No organizational data found in private directory"
        return 0
    fi
    
    # Load mission statement
    if [ -f "$org_dir/mission_statement.toml" ]; then
        log_info "Processing mission statement..."
        # Convert TOML to JSON and insert into database
        python3 -c "
import toml
import json
import psycopg2
import os

# Load mission statement
with open('$org_dir/mission_statement.toml', 'r') as f:
    mission_data = toml.load(f)

# Connect to database
conn = psycopg2.connect('$DATABASE_URL')
cur = conn.cursor()

# Insert organization record
cur.execute('''
    INSERT INTO organizations (
        id, mission_statement, creation_timestamp, current_phase,
        performance_metrics, character_development, financial_profile
    ) VALUES (
        gen_random_uuid(),
        %s,
        NOW(),
        'Active',
        '{}',
        '{}', 
        '{}'
    ) ON CONFLICT DO NOTHING
''', (mission_data['mission']['statement'],))

conn.commit()
conn.close()
print('Mission statement loaded successfully')
" 2>/dev/null || log_warn "Failed to load mission statement (Python/psycopg2 required)"
    fi
    
    # Load financial profile
    if [ -f "$org_dir/financial_profile.json" ]; then
        log_info "Processing financial profile..."
        # Insert financial data into database
        psql "$DATABASE_URL" -c "
        INSERT INTO organizations (
            id, mission_statement, creation_timestamp, current_phase,
            performance_metrics, character_development, financial_profile
        ) VALUES (
            gen_random_uuid(),
            'Financial Independence Mission',
            NOW(),
            'Active',
            '{}',
            '{}',
            '$(cat "$org_dir/financial_profile.json" | tr '\n' ' ')'
        ) ON CONFLICT (id) DO UPDATE SET
            financial_profile = EXCLUDED.financial_profile,
            updated_at = NOW();
        " >/dev/null 2>&1 || log_warn "Failed to load financial profile"
    fi
    
    # Load character development
    if [ -f "$org_dir/character_development.json" ]; then
        log_info "Processing character development data..."
        # Insert character development data
        psql "$DATABASE_URL" -c "
        UPDATE organizations SET 
            character_development = '$(cat "$org_dir/character_development.json" | tr '\n' ' ')',
            updated_at = NOW()
        WHERE id IN (SELECT id FROM organizations LIMIT 1);
        " >/dev/null 2>&1 || log_warn "Failed to load character development"
    fi
    
    log_success "Organizational data loading complete"
}

# Function to load persona configurations
load_persona_data() {
    log_info "Loading persona configurations..."
    
    local personas_dir="$PRIVATE_DIR/personas"
    if [ ! -d "$personas_dir" ]; then
        log_warn "No persona data found in private directory"
        return 0
    fi
    
    # Load Kaya persona
    local kaya_dir="$personas_dir/kaya"
    if [ -d "$kaya_dir" ]; then
        log_info "Loading Kaya persona configuration..."
        
        # Create persona configuration record
        psql "$DATABASE_URL" -c "
        INSERT INTO persona_configs (
            id, persona_name, personality_config, memory_data, knowledge_base,
            created_at, updated_at
        ) VALUES (
            gen_random_uuid(),
            'kaya',
            '$([ -f "$kaya_dir/personality.toml" ] && python3 -c "import toml,json; print(json.dumps(toml.load('$kaya_dir/personality.toml')))" 2>/dev/null || echo "{}"))',
            '$([ -f "$kaya_dir/memory.json" ] && cat "$kaya_dir/memory.json" | tr '\n' ' ' || echo "{}"))',
            '$([ -f "$kaya_dir/knowledge_base.json" ] && cat "$kaya_dir/knowledge_base.json" | tr '\n' ' ' || echo "{}"))',
            NOW(),
            NOW()
        ) ON CONFLICT (persona_name) DO UPDATE SET
            personality_config = EXCLUDED.personality_config,
            memory_data = EXCLUDED.memory_data,
            knowledge_base = EXCLUDED.knowledge_base,
            updated_at = NOW();
        " >/dev/null 2>&1 || log_warn "Failed to load Kaya persona (table may not exist)"
    fi
    
    log_success "Persona data loading complete"
}

# Function to verify installation
verify_installation() {
    log_info "Verifying installation..."
    
    # Check if tables exist
    local table_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM information_schema.tables 
        WHERE table_schema = 'public' AND table_type = 'BASE TABLE';
    " 2>/dev/null | tr -d ' ')
    
    if [ "$table_count" -gt 10 ]; then
        log_success "✓ Database schema installed ($table_count tables)"
    else
        log_error "✗ Database schema incomplete ($table_count tables)"
        exit 1
    fi
    
    # Check if pgvector extension is available
    local pgvector_check=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM pg_extension WHERE extname = 'vector';
    " 2>/dev/null | tr -d ' ')
    
    if [ "$pgvector_check" -gt 0 ]; then
        log_success "✓ pgvector extension installed"
    else
        log_warn "⚠ pgvector extension not found"
    fi
    
    # Check if organizational data exists
    local org_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM organizations;
    " 2>/dev/null | tr -d ' ')
    
    if [ "$org_count" -gt 0 ]; then
        log_success "✓ Organizational data loaded ($org_count records)"
    else
        log_warn "⚠ No organizational data found"
    fi
    
    log_success "Installation verification complete"
}

# Function to display summary
display_summary() {
    log_info "Installation Summary"
    echo "===================="
    echo "Database: $POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
    echo "User: $POSTGRES_USER"
    echo "Private Directory: $PRIVATE_DIR"
    echo ""
    echo "Next Steps:"
    echo "1. Start the application: docker-compose up -d"
    echo "2. Test the connection: cargo run --bin agentic -- status"
    echo "3. Create backups: ./scripts/database/backup.sh"
    echo ""
    log_success "Database installation complete!"
}

# Main execution function
main() {
    echo "🚀 Agentic Organization Database Installation"
    echo "============================================="
    
    check_prerequisites
    load_environment
    wait_for_database
    check_database_connection
    install_schema
    load_organizational_data
    load_persona_data
    verify_installation
    display_summary
}

# Show help if requested
if [[ "$1" == "--help" || "$1" == "-h" ]]; then
    echo "Agentic Organization Database Installation Script"
    echo ""
    echo "This script installs the database schema and loads organizational"
    echo "data from the private directory into a fresh database instance."
    echo ""
    echo "Prerequisites:"
    echo "  - Private directory configured (run ./scripts/setup-private.sh)"
    echo "  - Environment configured (run ./scripts/setup-config.sh)"
    echo "  - PostgreSQL database running and accessible"
    echo "  - Required tools: psql, docker, jq"
    echo ""
    echo "Usage:"
    echo "  $0              # Install database with organizational data"
    echo "  $0 --help      # Show this help message"
    echo ""
    echo "Environment Variables:"
    echo "  POSTGRES_HOST     # Database host (default: localhost)"
    echo "  POSTGRES_PORT     # Database port (default: 5432)"
    echo "  POSTGRES_DB       # Database name (default: agentic_org)"
    echo "  POSTGRES_USER     # Database user (default: agentic)"
    echo "  POSTGRES_PASSWORD # Database password (required)"
    exit 0
fi

# Execute main function
main "$@"
