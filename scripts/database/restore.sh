#!/bin/bash
# Database Restore Script
# Restores database from backup files in private directory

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

# Function to list available backups
list_backups() {
    log_info "Available backups:"
    echo ""
    
    if [ ! -d "$BACKUP_DIR" ]; then
        log_warn "No backup directory found: $BACKUP_DIR"
        return 1
    fi
    
    local backups=($(ls -t "$BACKUP_DIR"/full_backup_*.sql.gz 2>/dev/null))
    
    if [ ${#backups[@]} -eq 0 ]; then
        log_warn "No backup files found in $BACKUP_DIR"
        return 1
    fi
    
    echo "Full Database Backups:"
    for i in "${!backups[@]}"; do
        local backup=${backups[$i]}
        local filename=$(basename "$backup")
        local date=$(echo "$filename" | sed 's/full_backup_\([0-9]*_[0-9]*\)\.sql\.gz/\1/' | sed 's/_/ /')
        local size=$(ls -lh "$backup" | awk '{print $5}')
        printf "%2d. %s (%s) - %s\n" $((i+1)) "$date" "$size" "$filename"
    done
    
    echo ""
    return 0
}

# Function to select backup file
select_backup() {
    list_backups || exit 1
    
    echo -n "Select backup to restore (number): "
    read -r selection
    
    if ! [[ "$selection" =~ ^[0-9]+$ ]]; then
        log_error "Invalid selection. Please enter a number."
        exit 1
    fi
    
    local backups=($(ls -t "$BACKUP_DIR"/full_backup_*.sql.gz 2>/dev/null))
    local index=$((selection - 1))
    
    if [ $index -lt 0 ] || [ $index -ge ${#backups[@]} ]; then
        log_error "Invalid selection. Please choose a number between 1 and ${#backups[@]}."
        exit 1
    fi
    
    SELECTED_BACKUP="${backups[$index]}"
    log_success "Selected backup: $(basename "$SELECTED_BACKUP")"
}

# Function to confirm restoration
confirm_restore() {
    log_warn "⚠️  WARNING: This will completely replace the current database!"
    log_warn "Database: $POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
    log_warn "Backup: $(basename "$SELECTED_BACKUP")"
    echo ""
    echo -n "Are you sure you want to continue? (type 'yes' to confirm): "
    read -r confirmation
    
    if [ "$confirmation" != "yes" ]; then
        log_info "Restoration cancelled."
        exit 0
    fi
    
    log_info "Restoration confirmed. Proceeding..."
}

# Function to create safety backup before restore
create_safety_backup() {
    log_info "Creating safety backup of current database..."
    
    local safety_backup="$BACKUP_DIR/safety_backup_$(date +%Y%m%d_%H%M%S).sql"
    
    pg_dump "$DATABASE_URL" \
        --verbose \
        --clean \
        --if-exists \
        --format=plain \
        --file="$safety_backup" 2>/dev/null || {
        log_warn "Failed to create safety backup (database may not exist yet)"
        return 0
    }
    
    if [ -f "$safety_backup" ]; then
        gzip "$safety_backup"
        log_success "Safety backup created: $(basename "$safety_backup").gz"
    fi
}

# Function to restore database from backup
restore_database() {
    log_info "Restoring database from backup..."
    
    # Decompress backup file to temporary location
    local temp_backup="/tmp/agentic_restore_$(date +%s).sql"
    gunzip -c "$SELECTED_BACKUP" > "$temp_backup"
    
    # Restore database
    log_info "Executing database restore..."
    psql "$DATABASE_URL" -f "$temp_backup" --quiet
    
    if [ $? -eq 0 ]; then
        log_success "Database restored successfully"
    else
        log_error "Database restoration failed"
        rm -f "$temp_backup"
        exit 1
    fi
    
    # Cleanup temporary file
    rm -f "$temp_backup"
}

# Function to restore private directory data
restore_private_data() {
    log_info "Restoring private directory data..."
    
    # Restore organizational data from exports
    local org_dir="$PRIVATE_DIR/organizational"
    
    if [ -f "$org_dir/financial_profile_exported.json" ]; then
        log_info "Restoring financial profile from export..."
        psql "$DATABASE_URL" -c "
        UPDATE organizations SET 
            financial_profile = '$(cat "$org_dir/financial_profile_exported.json" | tr '\n' ' ')',
            updated_at = NOW()
        WHERE id IN (SELECT id FROM organizations LIMIT 1);
        " >/dev/null 2>&1 || log_warn "Failed to restore financial profile"
    fi
    
    if [ -f "$org_dir/character_development_exported.json" ]; then
        log_info "Restoring character development from export..."
        psql "$DATABASE_URL" -c "
        UPDATE organizations SET 
            character_development = '$(cat "$org_dir/character_development_exported.json" | tr '\n' ' ')',
            updated_at = NOW()
        WHERE id IN (SELECT id FROM organizations LIMIT 1);
        " >/dev/null 2>&1 || log_warn "Failed to restore character development"
    fi
    
    # Restore Kaya persona data
    local kaya_dir="$PRIVATE_DIR/personas/kaya"
    
    if [ -f "$kaya_dir/memory_exported.json" ]; then
        log_info "Restoring Kaya memory from export..."
        psql "$DATABASE_URL" -c "
        INSERT INTO persona_configs (
            id, persona_name, memory_data, created_at, updated_at
        ) VALUES (
            gen_random_uuid(), 'kaya', 
            '$(cat "$kaya_dir/memory_exported.json" | tr '\n' ' ')',
            NOW(), NOW()
        ) ON CONFLICT (persona_name) DO UPDATE SET
            memory_data = EXCLUDED.memory_data,
            updated_at = NOW();
        " >/dev/null 2>&1 || log_warn "Failed to restore Kaya memory (table may not exist)"
    fi
    
    log_success "Private data restoration complete"
}

# Function to verify restoration
verify_restore() {
    log_info "Verifying restoration..."
    
    # Check database connection
    if ! psql "$DATABASE_URL" -c "SELECT version();" >/dev/null 2>&1; then
        log_error "Database connection failed after restoration"
        exit 1
    fi
    
    # Check table count
    local table_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM information_schema.tables 
        WHERE table_schema = 'public' AND table_type = 'BASE TABLE';
    " 2>/dev/null | tr -d ' ')
    
    if [ "$table_count" -gt 5 ]; then
        log_success "✓ Database tables restored ($table_count tables)"
    else
        log_warn "⚠ Limited tables found ($table_count tables)"
    fi
    
    # Check organizational data
    local org_count=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM organizations;
    " 2>/dev/null | tr -d ' ')
    
    if [ "$org_count" -gt 0 ]; then
        log_success "✓ Organizational data restored ($org_count records)"
    else
        log_warn "⚠ No organizational data found"
    fi
    
    # Check pgvector extension
    local pgvector_check=$(psql "$DATABASE_URL" -t -c "
        SELECT COUNT(*) FROM pg_extension WHERE extname = 'vector';
    " 2>/dev/null | tr -d ' ')
    
    if [ "$pgvector_check" -gt 0 ]; then
        log_success "✓ pgvector extension available"
    else
        log_warn "⚠ pgvector extension not found"
    fi
    
    log_success "Restoration verification complete"
}

# Function to display summary
display_summary() {
    log_info "Restoration Summary"
    echo "==================="
    echo "Database: $POSTGRES_HOST:$POSTGRES_PORT/$POSTGRES_DB"
    echo "Backup File: $(basename "$SELECTED_BACKUP")"
    echo "Private Directory: $PRIVATE_DIR"
    echo ""
    echo "Next Steps:"
    echo "1. Test the application: docker-compose up -d"
    echo "2. Verify data integrity: cargo run --bin agentic -- status"
    echo "3. Check conversation history in private/memory/"
    echo ""
    log_success "Database restoration complete!"
}

# Main execution function
main() {
    echo "🔄 Agentic Organization Database Restore"
    echo "========================================"
    
    load_environment
    
    if [ -n "$1" ]; then
        # Restore from specific backup file
        if [ -f "$1" ]; then
            SELECTED_BACKUP="$1"
            log_info "Using specified backup: $(basename "$SELECTED_BACKUP")"
        else
            log_error "Backup file not found: $1"
            exit 1
        fi
    else
        # Interactive backup selection
        select_backup
    fi
    
    confirm_restore
    create_safety_backup
    restore_database
    restore_private_data
    verify_restore
    display_summary
}

# Show help if requested
if [[ "$1" == "--help" || "$1" == "-h" ]]; then
    echo "Agentic Organization Database Restore Script"
    echo ""
    echo "This script restores the database from backup files and updates"
    echo "private directory data from exported configurations."
    echo ""
    echo "Usage:"
    echo "  $0                           # Interactive backup selection"
    echo "  $0 /path/to/backup.sql.gz    # Restore from specific backup"
    echo "  $0 --list                    # List available backups"
    echo "  $0 --help                    # Show this help message"
    echo ""
    echo "⚠️  WARNING: This will completely replace the current database!"
    echo ""
    echo "What gets restored:"
    echo "  - Complete database schema and data"
    echo "  - Organizational configurations from private directory"
    echo "  - Persona data and memory from exports"
    echo "  - Knowledge base and conversation history"
    echo ""
    echo "Safety features:"
    echo "  - Creates safety backup before restoration"
    echo "  - Verification of restored data"
    echo "  - Confirmation prompts before destructive operations"
    exit 0
fi

# Handle list option
if [[ "$1" == "--list" ]]; then
    load_environment
    list_backups
    exit 0
fi

# Execute main function
main "$@"
