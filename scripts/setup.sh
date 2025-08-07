#!/bin/bash
# Main Agentic Rust Setup Script
# Orchestrates environment detection and Docker deployment

set -e

# Get the absolute path to the project root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DOCKER_DIR="$PROJECT_ROOT/infrastructure/docker"

# Color output for better readability
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Main execution
main() {
    log_info "Agentic Rust Project Setup"
    log_info "=========================="
    log_info "Project Root: $PROJECT_ROOT"
    log_info "Docker Infrastructure: $DOCKER_DIR"
    
    # Change to docker directory
    cd "$DOCKER_DIR"
    
    # Check if infrastructure setup exists
    if [ ! -f "./setup.sh" ]; then
        log_error "Infrastructure setup script not found at $DOCKER_DIR/setup.sh"
        exit 1
    fi
    
    # Make sure setup.sh is executable
    chmod +x ./setup.sh
    
    # Call the infrastructure setup with all arguments
    log_info "Calling infrastructure setup..."
    ./setup.sh "$@"
    
    # Return to project root
    cd "$PROJECT_ROOT"
    
    log_success "Setup completed successfully!"
    
    if [ -z "$1" ]; then
        log_info ""
        log_info "Available commands:"
        echo "  ./scripts/setup.sh up      - Start services"
        echo "  ./scripts/setup.sh build   - Build images"
        echo "  ./scripts/setup.sh logs    - View logs"
        echo "  ./scripts/setup.sh down    - Stop services"
        echo "  ./scripts/setup.sh restart - Restart services"
        echo "  ./scripts/setup.sh status  - Show service status"
        log_info ""
        log_info "Docker files are in: infrastructure/docker/"
        log_info "Main scripts are in: scripts/"
    fi
}

# Run main function with all arguments
main "$@"
