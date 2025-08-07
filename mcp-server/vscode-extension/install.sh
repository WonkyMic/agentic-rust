#!/bin/bash

# VSCode Extension Installation and Test Script
# Run this from the mcp-server/vscode-extension directory

echo "🚀 Installing Agentic MCP VSCode Extension..."

# 1. Build the Rust MCP server first
echo "📦 Building MCP server..."
cd ../../
cargo build --release
if [ $? -ne 0 ]; then
    echo "❌ Failed to build MCP server"
    exit 1
fi

# 2. Install extension dependencies and compile
echo "📦 Installing extension dependencies..."
cd mcp-server/vscode-extension
npm install

echo "🔨 Compiling TypeScript..."
npm run compile
if [ $? -ne 0 ]; then
    echo "❌ Failed to compile extension"
    exit 1
fi

# 3. Install the extension locally (development mode)
echo "📱 Installing extension in development mode..."
code --install-extension . --force

echo "✅ Installation complete!"
echo ""
echo "To verify the extension is working:"
echo "1. Open VS Code"
echo "2. Look for the 🔥 FIRE status in the status bar"
echo "3. Open Command Palette (Ctrl+Shift+P) and search for 'Agentic'"
echo "4. Try commands like:"
echo "   - Agentic: Chat with AI Department" 
echo "   - Agentic: Check FIRE Progress"
echo "   - Agentic: Open Agentic Chat"
echo ""
echo "🎉 Happy coding with your AI financial assistant!"
