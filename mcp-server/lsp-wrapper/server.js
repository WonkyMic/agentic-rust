# 🛠️ Complete IDE Integration Guide for Agentic MCP Server

## 🎯 Overview

Your Agentic MCP Server can be integrated into IDEs in multiple ways:
1. **VSCode Extension** (Primary) - Native integration with chat panel and context awareness
2. **Language Server Protocol (LSP)** - For any LSP-compatible IDE
3. **CLI Integration** - For terminal-based editors like Vim/Neovim
4. **Generic IDE Plugin** - For JetBrains IDEs, Sublime Text, etc.

## 🔧 Method 1: VSCode Extension (Recommended)

### Current Implementation Status
✅ **Complete VSCode extension ready** at `mcp-server/vscode-extension/`

### Features Included:
- 💬 **Chat Panel**: Integrated sidebar for direct AI conversations
- 📊 **Status Bar**: Real-time FIRE status and system health
- 🎯 **Context Awareness**: Automatic file/selection context passing
- ⚡ **Smart Suggestions**: Context-aware coding recommendations
- 🔥 **Fire Protocol**: Urgent analysis activation

### Installation Steps:

#### 1. Install Prerequisites
```bash
# Install Node.js (if not already installed)
# Download from https://nodejs.org/ or use package manager:
winget install OpenJS.NodeJS  # Windows
brew install node            # macOS
sudo apt install nodejs npm  # Ubuntu
```

#### 2. Build the Extension
```bash
cd /c/devnull/rust/agentic-rust/mcp-server/vscode-extension
npm install
npm run compile
```

#### 3. Install in VSCode
```bash
# Package the extension
npx vsce package

# Install the .vsix file
code --install-extension agentic-financial-ai-*.vsix
```

#### 4. Alternative: Development Mode
```bash
# Open extension in VSCode for development
code /c/devnull/rust/agentic-rust/mcp-server/vscode-extension

# Press F5 to launch Extension Development Host
# This opens a new VSCode window with your extension loaded
```

### Extension Usage:

#### Chat Panel
- **Location**: Activity Bar (left sidebar) - Agentic AI icon
- **Usage**: Type messages directly to your financial AI
- **Context**: Automatically includes current file and selection
- **Features**: 
  - Markdown rendering for formatted responses
  - Message history
  - Quick action buttons for FIRE status, departments

#### Status Bar Integration
- **Fire Status**: Shows current analysis level (🔥 HIGH/MEDIUM/LOW)
- **Department Activity**: Click to see active department processes
- **Quick Actions**: Right-click for context menu with tools

#### Context-Aware Suggestions
- **Trigger**: Automatic on file save or manual via Command Palette
- **Command**: `Agentic AI: Get Suggestions`
- **Context**: Considers file type, selected text, cursor position
- **Output**: Appears in chat panel with file-specific recommendations

## 🔧 Method 2: Language Server Protocol (LSP) Integration

### Create LSP Wrapper for MCP Server

<function_calls>
<invoke name="create_file">
<parameter name="content">#!/usr/bin/env node
// File: mcp-server/lsp-wrapper/server.js
// LSP wrapper for Agentic MCP Server

const { spawn } = require('child_process');
const {
    createConnection,
    TextDocuments,
    Diagnostic,
    DiagnosticSeverity,
    ProposedFeatures,
    InitializeParams,
    DidChangeConfigurationNotification,
    CompletionItem,
    CompletionItemKind,
    TextDocumentPositionParams,
    TextDocumentSyncKind,
    InitializeResult,
    HoverParams,
    Hover,
    MarkupKind,
    CodeActionParams,
    CodeAction,
    CodeActionKind
} = require('vscode-languageserver/node');

const { TextDocument } = require('vscode-languageserver-textdocument');

// Create LSP connection
const connection = createConnection(ProposedFeatures.all);
const documents = new TextDocuments(TextDocument);

let mcpServerProcess;
let mcpRequestId = 1;

// Start MCP Server process
function startMCPServer() {
    const mcpPath = '../target/release/agentic-mcp-server';
    mcpServerProcess = spawn(mcpPath, [], {
        stdio: ['pipe', 'pipe', 'pipe']
    });
    
    mcpServerProcess.on('error', (err) => {
        connection.console.error(`MCP Server error: ${err.message}`);
    });
    
    connection.console.info('Agentic MCP Server started via LSP');
}

// Send JSON-RPC request to MCP Server
async function sendMCPRequest(method, params = {}) {
    return new Promise((resolve, reject) => {
        const request = {
            jsonrpc: "2.0",
            id: mcpRequestId++,
            method,
            params
        };
        
        const requestStr = JSON.stringify(request) + '\n';
        mcpServerProcess.stdin.write(requestStr);
        
        // Listen for response
        const timeout = setTimeout(() => {
            reject(new Error('MCP request timeout'));
        }, 5000);
        
        mcpServerProcess.stdout.once('data', (data) => {
            clearTimeout(timeout);
            try {
                const response = JSON.parse(data.toString().trim());
                resolve(response.result);
            } catch (err) {
                reject(err);
            }
        });
    });
}

// LSP Initialize
connection.onInitialize((params) => {
    startMCPServer();
    
    const result = {
        capabilities: {
            textDocumentSync: TextDocumentSyncKind.Incremental,
            completionProvider: {
                resolveProvider: true,
                triggerCharacters: ['.', ':', '$']
            },
            hoverProvider: true,
            codeActionProvider: {
                codeActionKinds: [CodeActionKind.QuickFix, CodeActionKind.Refactor]
            }
        }
    };
    
    return result;
});

// Hover Provider - Show context-aware suggestions
connection.onHover(async (params) => {
    const document = documents.get(params.textDocument.uri);
    if (!document) return null;
    
    const position = params.position;
    const text = document.getText();
    const lines = text.split('\n');
    const currentLine = lines[position.line];
    
    try {
        const suggestions = await sendMCPRequest('tools/call', {
            name: 'ide_suggestions',
            arguments: {
                file_path: params.textDocument.uri,
                cursor_position: position,
                selected_text: currentLine.trim()
            }
        });
        
        if (suggestions && suggestions.content && suggestions.content[0]) {
            return {
                contents: {
                    kind: MarkupKind.Markdown,
                    value: suggestions.content[0].text
                }
            };
        }
    } catch (err) {
        connection.console.error(`Error getting suggestions: ${err.message}`);
    }
    
    return null;
});

// Completion Provider - Financial AI completions
connection.onCompletion(async (params) => {
    const document = documents.get(params.textDocument.uri);
    if (!document) return [];
    
    const position = params.position;
    const text = document.getText();
    const lines = text.split('\n');
    const currentLine = lines[position.line];
    const prefix = currentLine.substring(0, position.character);
    
    // Trigger on financial keywords
    if (prefix.includes('fire') || prefix.includes('budget') || prefix.includes('invest')) {
        try {
            const chatResponse = await sendMCPRequest('tools/call', {
                name: 'chat',
                arguments: {
                    message: `Code completion for: ${prefix}`,
                    context: `File: ${params.textDocument.uri}, Line: ${position.line + 1}`
                }
            });
            
            if (chatResponse && chatResponse.content && chatResponse.content[0]) {
                return [
                    {
                        label: '🔥 FIRE Analysis',
                        kind: CompletionItemKind.Snippet,
                        detail: 'Agentic Financial AI',
                        documentation: chatResponse.content[0].text,
                        insertText: '// ' + chatResponse.content[0].text.split('\n')[0]
                    }
                ];
            }
        } catch (err) {
            connection.console.error(`Error getting completions: ${err.message}`);
        }
    }
    
    return [];
});

// Code Actions - Quick fixes and refactoring
connection.onCodeAction(async (params) => {
    const document = documents.get(params.textDocument.uri);
    if (!document) return [];
    
    const actions = [];
    
    // Add "Get FIRE Status" action
    actions.push({
        title: '🔥 Get FIRE Status',
        kind: CodeActionKind.QuickFix,
        command: {
            title: 'Get FIRE Status',
            command: 'agentic.fire_status'
        }
    });
    
    // Add "Analyze with Financial AI" action
    actions.push({
        title: '📊 Analyze with Financial AI',
        kind: CodeActionKind.Refactor,
        command: {
            title: 'Analyze with Financial AI',
            command: 'agentic.analyze'
        }
    });
    
    return actions;
});

// Execute commands
connection.onExecuteCommand(async (params) => {
    switch (params.command) {
        case 'agentic.fire_status':
            try {
                const status = await sendMCPRequest('tools/call', {
                    name: 'fire_status',
                    arguments: {}
                });
                connection.window.showInformationMessage(
                    status.content[0].text.replace(/\*\*/g, '').substring(0, 100) + '...'
                );
            } catch (err) {
                connection.window.showErrorMessage(`Error: ${err.message}`);
            }
            break;
            
        case 'agentic.analyze':
            try {
                const analysis = await sendMCPRequest('tools/call', {
                    name: 'departments',
                    arguments: {}
                });
                connection.window.showInformationMessage('Departments activated for analysis');
            } catch (err) {
                connection.window.showErrorMessage(`Error: ${err.message}`);
            }
            break;
    }
});

// Document events
documents.onDidChangeContent((change) => {
    // Could trigger real-time analysis here
});

// Start listening
documents.listen(connection);
connection.listen();

connection.console.info('Agentic Financial AI LSP Server started');
