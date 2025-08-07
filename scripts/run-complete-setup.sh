#!/bin/bash
# Agentic Organization Complete Setup and Test Script
# Orchestrates the entire private directory system setup, testing, and deployment

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
BOLD='\033[1m'
NC='\033[0m' # No Color

# Logging functions
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }
log_header() { echo -e "${BOLD}${BLUE}$1${NC}"; }

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to check prerequisites
check_prerequisites() {
    log_header "🔍 Checking Prerequisites"
    echo "========================="
    
    local missing_deps=()
    
    # Check for required tools
    if ! command_exists "docker"; then
        missing_deps+=("docker")
    fi
    
    if ! command_exists "docker-compose"; then
        missing_deps+=("docker-compose")
    fi
    
    if ! command_exists "git"; then
        missing_deps+=("git")
    fi
    
    if ! command_exists "cargo"; then
        missing_deps+=("cargo (Rust)")
    fi
    
    # Optional but recommended tools
    local optional_tools=()
    if ! command_exists "python3"; then
        optional_tools+=("python3 (for enhanced validation)")
    fi
    
    if ! command_exists "bc"; then
        optional_tools+=("bc (for calculations)")
    fi
    
    if [ ${#missing_deps[@]} -eq 0 ]; then
        log_success "All required prerequisites are available"
        
        if [ ${#optional_tools[@]} -gt 0 ]; then
            log_warn "Optional tools missing: $(IFS=', '; echo "${optional_tools[*]}")"
            echo "  These tools provide enhanced functionality but are not required."
        fi
        
        return 0
    else
        log_error "Missing required dependencies: $(IFS=', '; echo "${missing_deps[*]}")"
        echo ""
        echo "Please install missing dependencies:"
        for dep in "${missing_deps[@]}"; do
            echo "  • $dep"
        done
        return 1
    fi
}

# Function to setup private directory
setup_private_directory() {
    log_header "🔒 Setting Up Private Directory"
    echo "==============================="
    
    if [ -f "$PROJECT_ROOT/scripts/setup-private.sh" ]; then
        if [ -d "$PROJECT_ROOT/private" ] && [ "$(ls -A "$PROJECT_ROOT/private" 2>/dev/null)" ]; then
            log_warn "Private directory already exists and contains files"
            echo -n "Do you want to reconfigure it? (y/N): "
            read -r reconfigure
            if [[ ! $reconfigure =~ ^[Yy]$ ]]; then
                log_info "Skipping private directory setup"
                return 0
            fi
        fi
        
        log_info "Running private directory setup..."
        cd "$PROJECT_ROOT"
        bash scripts/setup-private.sh
        log_success "Private directory setup completed"
    else
        log_error "Private directory setup script not found!"
        return 1
    fi
}

# Function to test private directory
test_private_directory() {
    log_header "🧪 Testing Private Directory System"
    echo "==================================="
    
    if [ -f "$PROJECT_ROOT/scripts/test/test-private.sh" ]; then
        log_info "Running private directory tests..."
        cd "$PROJECT_ROOT"
        bash scripts/test/test-private.sh
    else
        log_error "Private directory test script not found!"
        return 1
    fi
}

# Function to build Rust applications
build_rust_applications() {
    log_header "🦀 Building Rust Applications"
    echo "============================="
    
    log_info "Building in release mode..."
    cd "$PROJECT_ROOT"
    
    # Build all workspace members
    cargo build --release
    
    log_success "Rust applications built successfully"
    
    # Check that key binaries exist
    local binaries=(
        "target/release/agentic-mcp-server"
        "target/release/agentic-api-server"
        "target/release/agentic-cli"
    )
    
    # Add .exe extension on Windows
    if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
        binaries=("${binaries[@]/%/.exe}")
    fi
    
    for binary in "${binaries[@]}"; do
        if [ -f "$PROJECT_ROOT/$binary" ]; then
            log_success "✓ $binary"
        else
            log_warn "✗ $binary (may not be built)"
        fi
    done
}

# Function to setup database
setup_database() {
    log_header "🗄️  Setting Up Database"
    echo "======================="
    
    if [ -f "$PROJECT_ROOT/scripts/database/install.sh" ]; then
        log_info "Setting up database with organizational context..."
        cd "$PROJECT_ROOT"
        
        echo -n "Do you want to set up the database now? This will install schema and load private data. (Y/n): "
        read -r setup_db
        if [[ ! $setup_db =~ ^[Nn]$ ]]; then
            bash scripts/database/install.sh
            log_success "Database setup completed"
        else
            log_info "Skipping database setup (you can run ./scripts/database/install.sh later)"
        fi
    else
        log_error "Database setup script not found!"
        return 1
    fi
}

# Function to start services
start_services() {
    log_header "🚀 Starting Services"
    echo "===================="
    
    if [ -f "$PROJECT_ROOT/docker-compose.yml" ]; then
        log_info "Starting services with Docker Compose..."
        cd "$PROJECT_ROOT"
        
        # Check if services are already running
        if docker-compose ps | grep -q "Up"; then
            log_warn "Some services are already running"
            echo -n "Do you want to restart them? (y/N): "
            read -r restart_services
            if [[ $restart_services =~ ^[Yy]$ ]]; then
                docker-compose down
                docker-compose up -d
            else
                log_info "Keeping existing services running"
                return 0
            fi
        else
            docker-compose up -d
        fi
        
        # Wait a moment for services to start
        sleep 3
        
        # Check service status
        log_info "Checking service status..."
        docker-compose ps
        
        log_success "Services started successfully"
    else
        log_error "docker-compose.yml not found!"
        return 1
    fi
}

# Function to display Claude Desktop configuration instructions
show_claude_instructions() {
    log_header "🤖 Claude Desktop Integration"
    echo "============================="
    
    local claude_config="$PROJECT_ROOT/private/configurations/claude_desktop/claude_desktop_config.json"
    
    if [ -f "$claude_config" ]; then
        log_info "Claude Desktop configuration is ready!"
        echo ""
        echo "To integrate with Claude Desktop:"
        echo ""
        echo "1. Copy the configuration file:"
        echo "   From: $claude_config"
        echo "   To: ~/.config/claude-desktop/claude_desktop_config.json"
        echo ""
        echo "2. Or merge it with your existing configuration"
        echo ""
        echo "3. Restart Claude Desktop"
        echo ""
        echo "4. You'll then have access to these tools:"
        echo "   • ask_kaya - Strategic consultation with Kaya"
        echo "   • fire_status - Detailed FIRE calculations"
        echo "   • chat - AI department conversations"
        echo ""
        log_success "Claude Desktop integration ready"
    else
        log_warn "Claude Desktop configuration not found"
    fi
}

# Function to display summary and next steps
show_summary() {
    log_header "📋 Setup Complete - Summary"
    echo "==========================="
    
    echo ""
    echo "🎉 Congratulations! Your Agentic Organization system is ready!"
    echo ""
    echo "📁 What was created:"
    echo "   ✓ Private directory with secure organizational data"
    echo "   ✓ Kaya persona configuration with memory and knowledge"
    echo "   ✓ Financial profile and FIRE calculations"
    echo "   ✓ API configurations and Claude Desktop integration"
    echo "   ✓ Database installation and backup systems"
    echo "   ✓ Compiled Rust applications"
    echo ""
    echo "🔧 Services available:"
    echo "   • PostgreSQL database (with pgvector)"
    echo "   • Ollama LLM service"
    echo "   • Agentic API server"
    echo "   • MCP server for Claude integration"
    echo ""
    echo "🚀 How to use your system:"
    echo ""
    echo "1. 💬 Chat with Kaya via Claude Desktop:"
    echo "   Configure Claude Desktop with the provided config file"
    echo ""
    echo "2. 📊 Check your FIRE progress:"
    echo "   Use the ask_kaya or fire_status tools"
    echo ""
    echo "3. 🗄️  Access via API:"
    echo "   http://localhost:8080 (API server)"
    echo "   http://localhost:11434 (Ollama)"
    echo ""
    echo "4. 💾 Backup your data:"
    echo "   ./scripts/database/backup.sh"
    echo ""
    echo "5. 🔄 Restore from backup:"
    echo "   ./scripts/database/restore.sh"
    echo ""
    echo "📖 Important files:"
    echo "   • private/organizational/ - Your personal data"
    echo "   • private/configurations/ - API keys and settings"
    echo "   • private/personas/kaya/ - Kaya's personality and memory"
    echo ""
    echo "⚠️  Security reminders:"
    echo "   • Never commit the private/ directory to Git"
    echo "   • Keep your API keys secure"
    echo "   • Regular backups are recommended"
    echo ""
    log_success "Setup completed successfully!"
}

# Function to handle errors
handle_error() {
    local exit_code=$?
    log_error "Setup failed with exit code $exit_code"
    echo ""
    echo "🔧 Troubleshooting tips:"
    echo "   • Check that all prerequisites are installed"
    echo "   • Ensure Docker is running"
    echo "   • Check that ports 8080, 5432, 11434 are available"
    echo "   • Review error messages above"
    echo ""
    echo "📖 For detailed help:"
    echo "   • Check README.md"
    echo "   • Run individual setup scripts manually"
    echo "   • Review OPERATIONS_MANUAL.md"
    exit $exit_code
}

# Function to show help
show_help() {
    echo "Agentic Organization Complete Setup Script"
    echo ""
    echo "This script orchestrates the complete setup of your personal Agentic Organization system."
    echo ""
    echo "Usage:"
    echo "  $0 [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  --help, -h          Show this help message"
    echo "  --skip-private      Skip private directory setup"
    echo "  --skip-build        Skip Rust application building"
    echo "  --skip-database     Skip database setup"
    echo "  --skip-services     Skip starting Docker services"
    echo "  --test-only         Only run tests, don't setup"
    echo ""
    echo "What this script does:"
    echo "  1. ✅ Check prerequisites (Docker, Rust, Git)"
    echo "  2. 🔒 Set up private directory with your personal data"
    echo "  3. 🧪 Test the private directory system"
    echo "  4. 🦀 Build Rust applications"
    echo "  5. 🗄️  Set up database with organizational context"
    echo "  6. 🚀 Start all services via Docker Compose"
    echo "  7. 🤖 Show Claude Desktop integration instructions"
    echo ""
    echo "Prerequisites:"
    echo "  • Docker and Docker Compose"
    echo "  • Rust toolchain (cargo)"
    echo "  • Git"
    echo "  • Python3 (optional, for enhanced validation)"
    echo ""
    echo "The setup is interactive and will ask for your:"
    echo "  • Personal mission statement"
    echo "  • FIRE (Financial Independence) goals"
    echo "  • Career and development objectives"
    echo "  • API keys (optional)"
    echo ""
}

# Main execution function
main() {
    # Set up error handling
    trap handle_error ERR
    
    # Parse command line arguments
    local skip_private=false
    local skip_build=false
    local skip_database=false
    local skip_services=false
    local test_only=false
    
    while [[ $# -gt 0 ]]; do
        case $1 in
            --help|-h)
                show_help
                exit 0
                ;;
            --skip-private)
                skip_private=true
                shift
                ;;
            --skip-build)
                skip_build=true
                shift
                ;;
            --skip-database)
                skip_database=true
                shift
                ;;
            --skip-services)
                skip_services=true
                shift
                ;;
            --test-only)
                test_only=true
                shift
                ;;
            *)
                log_error "Unknown option: $1"
                echo "Use --help for usage information"
                exit 1
                ;;
        esac
    done
    
    echo "🏢 Agentic Organization - Complete Setup"
    echo "========================================"
    echo ""
    
    # Check prerequisites first
    check_prerequisites
    echo ""
    
    if [ "$test_only" = true ]; then
        test_private_directory
        exit 0
    fi
    
    # Run setup steps
    if [ "$skip_private" = false ]; then
        setup_private_directory
        echo ""
    fi
    
    # Always test after private setup
    test_private_directory
    echo ""
    
    if [ "$skip_build" = false ]; then
        build_rust_applications
        echo ""
    fi
    
    if [ "$skip_database" = false ]; then
        setup_database
        echo ""
    fi
    
    if [ "$skip_services" = false ]; then
        start_services
        echo ""
    fi
    
    show_claude_instructions
    echo ""
    
    show_summary
}

# Execute main function with all arguments
main "$@"
