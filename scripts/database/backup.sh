#!/bin/bash
# Database Backup and Export Script
# Exports database contents and stores in private directory

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
PRIVATE_DIR="$PROJECT_ROOT/private"
BACKUP_DIR="$PRIVATE_DIR/data/database_backups"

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

# Function to create backup directory
create_backup_directory() {
    log_info "Creating backup directory..."
    
    mkdir -p "$BACKUP_DIR"
    mkdir -p "$PRIVATE_DIR/organizational"
    mkdir -p "$PRIVATE_DIR/personas/kaya"
    mkdir -p "$PRIVATE_DIR/knowledge"
    mkdir -p "$PRIVATE_DIR/memory/conversation_history"
    
    log_success "Backup directory ready: $BACKUP_DIR"
}

# Function to create full database backup
create_full_backup() {
    local timestamp=$(date +"%Y%m%d_%H%M%S")
    local backup_file="$BACKUP_DIR/full_backup_$timestamp.sql"
    
    log_info "Creating full database backup..."
    
    pg_dump "$DATABASE_URL" \
        --verbose \
        --clean \
        --if-exists \
        --create \
        --format=plain \
        --file="$backup_file"
    
    if [ $? -eq 0 ]; then
        log_success "Full backup created: $(basename "$backup_file")"
        
        # Compress the backup
        gzip "$backup_file"
        log_success "Backup compressed: $(basename "$backup_file").gz"
    else
        log_error "Failed to create full backup"
        exit 1
    fi
}

# Function to export organizational data
export_organizational_data() {
    log_info "Exporting organizational data..."
    
    # Export organizations table
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            id, mission_statement, creation_timestamp, current_phase,
            performance_metrics, character_development, financial_profile,
            created_at, updated_at
        FROM organizations
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/organizations_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No organizations data to export"
    
    # Export department data
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            department_id, organization_id, department_type, department_name,
            current_mode, working_memory, created_at, last_activity,
            message_count, successful_actions
        FROM departments
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/departments_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No departments data to export"
    
    # Export financial profiles as JSON
    psql "$DATABASE_URL" -t -c "
    SELECT financial_profile 
    FROM organizations 
    WHERE financial_profile IS NOT NULL 
    LIMIT 1;
    " > "$PRIVATE_DIR/organizational/financial_profile_exported.json" 2>/dev/null || log_warn "No financial profile to export"
    
    # Export character development as JSON
    psql "$DATABASE_URL" -t -c "
    SELECT character_development 
    FROM organizations 
    WHERE character_development IS NOT NULL 
    LIMIT 1;
    " > "$PRIVATE_DIR/organizational/character_development_exported.json" 2>/dev/null || log_warn "No character development to export"
    
    log_success "Organizational data export complete"
}

# Function to export conversation history
export_conversation_history() {
    log_info "Exporting conversation history..."
    
    # Export conversation archives
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            id, organization_id, title, content, archived_at,
            conversation_type, significance, created_at
        FROM conversation_archives
        ORDER BY archived_at DESC
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/conversation_archives_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No conversation archives to export"
    
    # Export individual conversation files
    local conv_dir="$PRIVATE_DIR/memory/conversation_history"
    mkdir -p "$conv_dir"
    
    psql "$DATABASE_URL" -t -c "
    SELECT 
        id || '|' || title || '|' || archived_at || '|' || content
    FROM conversation_archives 
    ORDER BY archived_at DESC;
    " 2>/dev/null | while IFS='|' read -r id title date content; do
        if [ -n "$id" ]; then
            local filename="conv_${id}_$(echo "$date" | tr ':' '-' | tr ' ' '_').txt"
            echo "Title: $title" > "$conv_dir/$filename"
            echo "Date: $date" >> "$conv_dir/$filename"
            echo "ID: $id" >> "$conv_dir/$filename"
            echo "---" >> "$conv_dir/$filename"
            echo "$content" >> "$conv_dir/$filename"
        fi
    done || log_warn "No conversation history to export"
    
    log_success "Conversation history export complete"
}

# Function to export knowledge base
export_knowledge_base() {
    log_info "Exporting knowledge base..."
    
    # Export documents
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            id, title, content, source_url, document_type,
            created_at, updated_at
        FROM documents
        ORDER BY created_at DESC
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/documents_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No documents to export"
    
    # Export document embeddings
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            id, document_id, chunk_text, chunk_index, created_at
        FROM content_chunks
        ORDER BY document_id, chunk_index
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/content_chunks_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No content chunks to export"
    
    # Export tags
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT id, name, color, description, created_at
        FROM tags
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/tags_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No tags to export"
    
    log_success "Knowledge base export complete"
}

# Function to export persona configurations
export_persona_data() {
    log_info "Exporting persona configurations..."
    
    # Export persona configs if table exists
    psql "$DATABASE_URL" -c "
    COPY (
        SELECT 
            id, persona_name, personality_config, memory_data, 
            knowledge_base, created_at, updated_at
        FROM persona_configs
    ) TO STDOUT WITH CSV HEADER
    " > "$BACKUP_DIR/persona_configs_$(date +%Y%m%d_%H%M%S).csv" 2>/dev/null || log_warn "No persona configs to export"
    
    # Export Kaya-specific data
    psql "$DATABASE_URL" -t -c "
    SELECT memory_data 
    FROM persona_configs 
    WHERE persona_name = 'kaya' 
    LIMIT 1;
    " > "$PRIVATE_DIR/personas/kaya/memory_exported.json" 2>/dev/null || log_warn "No Kaya memory to export"
    
    psql "$DATABASE_URL" -t -c "
    SELECT knowledge_base 
    FROM persona_configs 
    WHERE persona_name = 'kaya' 
    LIMIT 1;
    " > "$PRIVATE_DIR/personas/kaya/knowledge_base_exported.json" 2>/dev/null || log_warn "No Kaya knowledge base to export"
    
    log_success "Persona data export complete"
}

# Function to create metadata file
create_metadata() {
    local timestamp=$(date +"%Y-%m-%d %H:%M:%S")
    local metadata_file="$BACKUP_DIR/backup_metadata_$(date +%Y%m%d_%H%M%S).json"
    
    log_info "Creating backup metadata..."
    
    # Get database statistics
    local table_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM information_schema.tables 
        WHERE table_schema = 'public' AND table_type = 'BASE TABLE';
    " 2>/dev/null | tr -d ' ')
    
    local org_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM organizations;
    " 2>/dev/null | tr -d ' ')
    
    local dept_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM departments;
    " 2>/dev/null | tr -d ' ')
    
    local doc_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM documents;
    " 2>/dev/null | tr -d ' ')
    
    local conv_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM conversation_archives;
    " 2>/dev/null | tr -d ' ')
    
    # Create metadata JSON
    cat > "$metadata_file" << EOF
{
  "backup_info": {
    "timestamp": "$timestamp",
    "database": {
      "host": "$POSTGRES_HOST",
      "port": $POSTGRES_PORT,
      "database": "$POSTGRES_DB",
      "user": "$POSTGRES_USER"
    },
    "statistics": {
      "total_tables": ${table_count:-0},
      "organizations": ${org_count:-0},
      "departments": ${dept_count:-0},
      "documents": ${doc_count:-0},
      "conversations": ${conv_count:-0}
    },
    "backup_location": "$BACKUP_DIR",
    "private_directory": "$PRIVATE_DIR"
  },
  "files_created": [
    "full_backup_$(date +%Y%m%d_%H%M%S).sql.gz",
    "organizations_$(date +%Y%m%d_%H%M%S).csv",
    "departments_$(date +%Y%m%d_%H%M%S).csv",
    "documents_$(date +%Y%m%d_%H%M%S).csv",
    "conversation_archives_$(date +%Y%m%d_%H%M%S).csv",
    "content_chunks_$(date +%Y%m%d_%H%M%S).csv",
    "tags_$(date +%Y%m%d_%H%M%S).csv",
    "persona_configs_$(date +%Y%m%d_%H%M%S).csv"
  ],
  "private_exports": [
    "organizational/financial_profile_exported.json",
    "organizational/character_development_exported.json",
    "personas/kaya/memory_exported.json",
    "personas/kaya/knowledge_base_exported.json",
    "memory/conversation_history/"
  ]
}
EOF
    
    log_success "Backup metadata created: $(basename "$metadata_file")"
}

# Function to cleanup old backups
cleanup_old_backups() {
    local retention_days=${1:-30}
    
    log_info "Cleaning up backups older than $retention_days days..."
    
    # Remove old backup files
    find "$BACKUP_DIR" -name "*.sql.gz" -mtime +$retention_days -delete 2>/dev/null || true
    find "$BACKUP_DIR" -name "*.csv" -mtime +$retention_days -delete 2>/dev/null || true
    find "$BACKUP_DIR" -name "*.json" -mtime +$retention_days -delete 2>/dev/null || true
    
    # Remove old conversation files
    find "$PRIVATE_DIR/memory/conversation_history" -name "conv_*.txt" -mtime +$retention_days -delete 2>/dev/null || true
    
    log_success "Old backups cleaned up"
}

# Function to display backup summary
display_summary() {
    log_info "Backup Summary"
    echo "==============="
    echo "Database: $POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
    echo "Backup Directory: $BACKUP_DIR"
    echo "Private Directory: $PRIVATE_DIR"
    echo ""
    
    # Show backup files created
    echo "Files created:"
    ls -la "$BACKUP_DIR"/*$(date +%Y%m%d)* 2>/dev/null | tail -10 || echo "No backup files found"
    
    echo ""
    echo "Private exports updated:"
    ls -la "$PRIVATE_DIR/organizational"/*exported* 2>/dev/null || echo "No organizational exports"
    ls -la "$PRIVATE_DIR/personas/kaya"/*exported* 2>/dev/null || echo "No persona exports"
    
    echo ""
    log_success "Database backup and export complete!"
}

# Main execution function
main() {
    echo "💾 Agentic Organization Database Backup & Export"
    echo "================================================="
    
    load_environment
    create_backup_directory
    create_full_backup
    export_organizational_data
    export_conversation_history
    export_knowledge_base
    export_persona_data
    create_metadata
    cleanup_old_backups
    display_summary
}

# Show help if requested
if [[ "$1" == "--help" || "$1" == "-h" ]]; then
    echo "Agentic Organization Database Backup & Export Script"
    echo ""
    echo "This script creates comprehensive backups of the database and exports"
    echo "organizational data to the private directory for safekeeping."
    echo ""
    echo "Usage:"
    echo "  $0                    # Create full backup and export data"
    echo "  $0 --cleanup 7        # Cleanup backups older than 7 days"
    echo "  $0 --help            # Show this help message"
    echo ""
    echo "What gets backed up:"
    echo "  - Full database dump (compressed)"
    echo "  - Organizational data → private/organizational/"
    echo "  - Conversation history → private/memory/conversation_history/"
    echo "  - Knowledge base documents → backup files"
    echo "  - Persona configurations → private/personas/"
    echo "  - Backup metadata and statistics"
    echo ""
    echo "Environment Variables:"
    echo "  POSTGRES_HOST     # Database host (default: localhost)"
    echo "  POSTGRES_PORT     # Database port (default: 5432)"
    echo "  POSTGRES_DB       # Database name (default: agentic_org)"
    echo "  POSTGRES_USER     # Database user (default: agentic)"
    echo "  POSTGRES_PASSWORD # Database password (required)"
    exit 0
fi

# Handle cleanup option
if [[ "$1" == "--cleanup" ]]; then
    if [[ -n "$2" && "$2" =~ ^[0-9]+$ ]]; then
        load_environment
        cleanup_old_backups "$2"
        exit 0
    else
        log_error "Invalid cleanup days specified. Use: $0 --cleanup <days>"
        exit 1
    fi
fi

# Execute main function
main "$@"
