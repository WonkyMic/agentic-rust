#!/bin/bash
# Cross-platform script runner for Agentic Organization

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMAND="${1:-help}"

# Check if Docker is running
check_docker() {
    if ! command -v docker >/dev/null 2>&1; then
        echo "❌ Docker not found. Please install Docker first."
        exit 1
    fi
    
    if ! docker version >/dev/null 2>&1; then
        echo "❌ Docker is not running. Please start Docker Desktop first."
        echo "   On Windows: Start Docker Desktop from the Start menu"
        echo "   On macOS: Start Docker Desktop from Applications"
        echo "   On Linux: Run 'sudo systemctl start docker'"
        exit 1
    fi
}

# Detect docker-compose command
detect_compose() {
    if command -v docker-compose >/dev/null 2>&1; then
        COMPOSE_CMD="docker-compose"
    elif docker compose version >/dev/null 2>&1; then
        COMPOSE_CMD="docker compose"
    else
        echo "❌ Docker Compose not found"
        exit 1
    fi
}

case "$COMMAND" in
    "start")
        echo "🚀 Starting Agentic Organization..."
        check_docker
        detect_compose
        echo "📦 Building and starting services..."
        $COMPOSE_CMD up --build -d
        if [ $? -eq 0 ]; then
            echo "✅ Services started!"
            echo ""
            echo "📊 Service Status:"
            $COMPOSE_CMD ps
            echo ""
            echo "🔍 To view logs: $COMPOSE_CMD logs -f agentic"
            echo "🛑 To stop services: $COMPOSE_CMD down"
            echo "🗄️  Database available at: localhost:5432"
        else
            echo "❌ Failed to start services"
            exit 1
        fi
        ;;
    "stop")
        echo "🛑 Stopping services..."
        detect_compose
        $COMPOSE_CMD down
        echo "✅ Services stopped!"
        ;;
    "test")
        echo "🧪 Running tests..."
        check_docker
        detect_compose
        echo "📊 Service Status:"
        $COMPOSE_CMD ps
        echo ""
        echo "🗄️  Testing PostgreSQL..."
        $COMPOSE_CMD exec postgres pg_isready -U agentic -d agentic
        echo "✅ PostgreSQL is healthy"
        echo ""
        echo "📱 Testing application..."
        $COMPOSE_CMD exec agentic agentic --version
        echo "✅ Application is working"
        ;;
    "clean")
        echo "🧹 Cleaning environment..."
        detect_compose
        $COMPOSE_CMD down -v --rmi all --remove-orphans
        docker system prune -f
        echo "✅ Environment cleaned!"
        ;;
    "shell")
        echo "💻 Starting interactive shell..."
        detect_compose
        echo "Available commands:"
        echo "  agentic --help       # Show help"
        echo "  agentic status       # Check status"
        echo "  exit                 # Exit shell"
        echo ""
        $COMPOSE_CMD exec agentic bash
        ;;
    "help")
        echo ""
        echo "🤖 Agentic Organization - Docker Management"
        echo ""
        echo "Usage: ./scripts/run.sh [command]"
        echo ""
        echo "Commands:"
        echo "  start    🚀 Start all services"
        echo "  stop     🛑 Stop all services" 
        echo "  test     🧪 Run tests"
        echo "  clean    🧹 Clean environment"
        echo "  shell    💻 Interactive shell"
        echo "  help     ❓ Show help"
        echo ""
        echo "Prerequisites:"
        echo "  - Docker Desktop installed and running"
        echo "  - Docker Compose available"
        echo ""
        ;;
    *)
        echo "❌ Unknown command: $COMMAND"
        $0 help
        exit 1
        ;;
esac
