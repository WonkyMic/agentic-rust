#!/bin/bash

echo "🧪 MCP Server Verification Test"
echo "==============================="
echo

# Test 1: Initialize
echo "📋 Test 1: Initialize MCP Server"
INIT_RESULT=$(echo '{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$INIT_RESULT" | grep -q '"result"'; then
    echo "✅ Initialize: PASSED"
else
    echo "❌ Initialize: FAILED"
    exit 1
fi

# Test 2: Tools List
echo "📋 Test 2: List Available Tools"
TOOLS_RESULT=$(echo '{"jsonrpc": "2.0", "id": 2, "method": "tools/list"}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$TOOLS_RESULT" | grep -q '"chat"'; then
    echo "✅ Tools List: PASSED"
else
    echo "❌ Tools List: FAILED"
    exit 1
fi

# Test 3: Chat Tool
echo "📋 Test 3: Chat Tool"
CHAT_RESULT=$(echo '{"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "chat", "arguments": {"message": "Hello AI!"}}}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$CHAT_RESULT" | grep -q '"result"'; then
    echo "✅ Chat Tool: PASSED"
else
    echo "❌ Chat Tool: FAILED"
    exit 1
fi

# Test 4: Fire Status
echo "📋 Test 4: Fire Status Tool"
FIRE_RESULT=$(echo '{"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "fire_status", "arguments": {}}}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$FIRE_RESULT" | grep -q '"result"'; then
    echo "✅ Fire Status: PASSED"
else
    echo "❌ Fire Status: FAILED"
    exit 1
fi

# Test 5: Departments
echo "📋 Test 5: Departments Tool"
DEPT_RESULT=$(echo '{"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "departments", "arguments": {}}}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$DEPT_RESULT" | grep -q '"result"'; then
    echo "✅ Departments: PASSED"
else
    echo "❌ Departments: FAILED"
    exit 1
fi

# Test 6: IDE Suggestions
echo "📋 Test 6: IDE Suggestions Tool"
IDE_RESULT=$(echo '{"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "ide_suggestions", "arguments": {"file_path": "finance.rs", "selected_text": "async fn calculate_returns()"}}}' | ./target/release/agentic-mcp-server 2>/dev/null)
if echo "$IDE_RESULT" | grep -q '"result"'; then
    echo "✅ IDE Suggestions: PASSED"
else
    echo "❌ IDE Suggestions: FAILED"
    exit 1
fi

echo
echo "🎉 All MCP Server Tests PASSED!"
echo
echo "🔧 Setup Status:"
echo "=================="
echo "✅ MCP Server Binary: Ready"
echo "✅ JSON-RPC Protocol: Working"
echo "✅ All Tools: Functional"
echo "📝 Claude Desktop: Config available (manual setup needed)"
echo "📝 VSCode Extension: Available (npm install needed)"
echo
echo "🚀 Next Steps:"
echo "=============="
echo "1. For Claude Desktop:"
echo "   - Copy claude_desktop_config.json to your Claude config directory"
echo "   - Restart Claude Desktop"
echo "   - Test the financial AI tools!"
echo
echo "2. For VSCode Integration:"
echo "   - Install Node.js if not available"
echo "   - cd mcp-server/vscode-extension && npm install && npm run compile"
echo "   - Install the extension in VSCode"
echo
echo "3. Ready to use! Try asking about your FIRE status or financial analysis!"
