#!/bin/bash
# MCP Server Setup Script
# Sets up Agentic MCP Server for VSCode and Claude Desktop integration

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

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

# Get project root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

log_info "🤖 Agentic MCP Server Setup"
log_info "=========================="

# Build the MCP server
log_info "🔨 Building MCP Server..."
cd "$PROJECT_ROOT"
cargo build --release --bin agentic-mcp-server

if [ $? -eq 0 ]; then
    log_success "✅ MCP Server built successfully"
    MCP_SERVER_PATH="$PROJECT_ROOT/target/release/agentic-mcp-server"
else
    log_error "❌ Failed to build MCP server"
    exit 1
fi

# Function to setup Claude Desktop integration
setup_claude_desktop() {
    log_info "🎯 Setting up Claude Desktop integration..."
    
    # Determine Claude Desktop config path based on OS
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        CLAUDE_CONFIG_DIR="$HOME/Library/Application Support/Claude"
    elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
        # Linux
        CLAUDE_CONFIG_DIR="$HOME/.config/claude-desktop"
    elif [[ "$OSTYPE" == "msys" || "$OSTYPE" == "cygwin" || "$OSTYPE" == "win32" ]]; then
        # Windows (Git Bash, Cygwin, or native)
        CLAUDE_CONFIG_DIR="$APPDATA/Claude"
    else
        log_warning "⚠️  Unknown OS type: $OSTYPE. Please manually configure Claude Desktop."
        return 1
    fi

    # Create config directory if it doesn't exist
    mkdir -p "$CLAUDE_CONFIG_DIR"

    # Copy or update Claude Desktop config
    CLAUDE_CONFIG_FILE="$CLAUDE_CONFIG_DIR/claude_desktop_config.json"
    SOURCE_CONFIG="$PROJECT_ROOT/mcp-server/claude-desktop/claude_desktop_config.json"

    if [ -f "$CLAUDE_CONFIG_FILE" ]; then
        log_warning "⚠️  Claude Desktop config already exists at $CLAUDE_CONFIG_FILE"
        log_info "📋 You may need to manually merge the configuration."
        log_info "Source config: $SOURCE_CONFIG"
    else
        # Update the config with the correct path to our MCP server
        sed "s|\"command\": \"agentic-mcp-server\"|\"command\": \"$MCP_SERVER_PATH\"|g" \
            "$SOURCE_CONFIG" > "$CLAUDE_CONFIG_FILE"
        log_success "✅ Claude Desktop config created at $CLAUDE_CONFIG_FILE"
    fi

    log_info "📝 Claude Desktop Integration Instructions:"
    echo "   1. Restart Claude Desktop application"
    echo "   2. The Agentic Financial AI should appear in your available tools"
    echo "   3. You can now chat with your AI financial departments directly in Claude!"
    echo ""
    echo "   Available prompts:"
    echo "   - 'Check my FIRE status'"
    echo "   - 'Analyze my budget'"
    echo "   - 'Review my investments'"
    echo "   - 'Chat with Statistics department about...'"
}

# Function to setup VSCode extension
setup_vscode_extension() {
    log_info "🎨 Setting up VSCode extension..."
    
    EXTENSION_DIR="$PROJECT_ROOT/mcp-server/vscode-extension"
    
    if command -v npm >/dev/null 2>&1; then
        cd "$EXTENSION_DIR"
        
        log_info "📦 Installing extension dependencies..."
        npm install
        
        log_info "🔨 Compiling TypeScript..."
        npm run compile
        
        # Update extension configuration with correct MCP server path
        PACKAGE_JSON="$EXTENSION_DIR/package.json"
        if command -v jq >/dev/null 2>&1; then
            jq --arg path "$MCP_SERVER_PATH" \
               '.contributes.configuration.properties."agentic.mcpServerPath".default = $path' \
               "$PACKAGE_JSON" > "$PACKAGE_JSON.tmp" && mv "$PACKAGE_JSON.tmp" "$PACKAGE_JSON"
        fi
        
        log_info "📝 VSCode Extension Setup Instructions:"
        echo "   1. Open VSCode"
        echo "   2. Press Ctrl+Shift+P (Cmd+Shift+P on Mac)"
        echo "   3. Type 'Extensions: Install from VSIX...'"
        echo "   4. Or manually install using:"
        echo "      code --install-extension $EXTENSION_DIR"
        echo ""
        echo "   Features:"
        echo "   - 🔥 FIRE progress in status bar"
        echo "   - 💬 Chat with AI departments in sidebar"
        echo "   - 💡 Context-aware financial suggestions"
        echo "   - ⚡ Quick financial actions"
        
    else
        log_warning "⚠️  npm not found. Please install Node.js to set up VSCode extension."
        log_info "📝 Manual VSCode setup:"
        echo "   1. Install Node.js and npm"
        echo "   2. Run: cd $EXTENSION_DIR && npm install && npm run compile"
        echo "   3. Install the extension in VSCode"
    fi
}

# Function to test MCP server
test_mcp_server() {
    log_info "🧪 Testing MCP Server..."
    
    # Start server in background for testing
    "$MCP_SERVER_PATH" &
    SERVER_PID=$!
    
    # Give it a moment to start
    sleep 2
    
    # Test if server is responding (basic check)
    if kill -0 $SERVER_PID 2>/dev/null; then
        log_success "✅ MCP Server is running (PID: $SERVER_PID)"
        kill $SERVER_PID
    else
        log_error "❌ MCP Server failed to start properly"
        return 1
    fi
}

# Main setup flow
main() {
    case "${1:-all}" in
        "claude")
            setup_claude_desktop
            ;;
        "vscode")
            setup_vscode_extension
            ;;
        "test")
            test_mcp_server
            ;;
        "all")
            setup_claude_desktop
            echo ""
            setup_vscode_extension
            echo ""
            test_mcp_server
            ;;
        *)
            log_info "Usage: $0 [claude|vscode|test|all]"
            log_info ""
            log_info "Options:"
            echo "  claude  - Setup Claude Desktop integration only"
            echo "  vscode  - Setup VSCode extension only"
            echo "  test    - Test MCP server functionality"
            echo "  all     - Setup everything (default)"
            exit 1
            ;;
    esac

    log_success "🎉 MCP Server setup completed!"
    log_info ""
    log_info "Next steps:"
    echo "  1. Start your services: ./scripts/setup.sh up"
    echo "  2. Test the MCP server: $MCP_SERVER_PATH"
    echo "  3. Open Claude Desktop or VSCode to use the integration"
    echo ""
    log_info "Troubleshooting:"
    echo "  - Check logs: RUST_LOG=debug $MCP_SERVER_PATH"
    echo "  - Verify Claude config: cat $CLAUDE_CONFIG_DIR/claude_desktop_config.json"
    echo "  - VSCode command palette: 'Agentic: Open Chat'"
}

main "$@"
