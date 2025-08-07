"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.activate = activate;
exports.deactivate = deactivate;
const vscode = __importStar(require("vscode"));
const child_process_1 = require("child_process");
const path = __importStar(require("path"));
class KayaExtension {
    constructor(context) {
        this.context = context;
        this.mcpProcess = null;
        this.statusBarItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
        this.statusBarItem.command = 'kaya.openChat';
        this.statusBarItem.text = '🗣️ Kaya';
        this.statusBarItem.tooltip = 'Chat with Kaya about organizational capabilities';
        this.statusBarItem.show();
    }
    async startMCPServer() {
        try {
            const mcpPath = path.join(this.context.extensionPath, '..', '..', 'target', 'debug', 'agentic-mcp-server.exe');
            this.mcpProcess = (0, child_process_1.spawn)(mcpPath, [], {
                stdio: ['pipe', 'pipe', 'pipe'],
                cwd: path.dirname(mcpPath)
            });
            if (this.mcpProcess.stderr) {
                this.mcpProcess.stderr.on('data', (data) => {
                    console.error('Kaya MCP Server stderr:', data.toString());
                });
            }
            vscode.window.showInformationMessage('🗣️ Kaya consultant is ready!');
        }
        catch (error) {
            vscode.window.showErrorMessage(`Failed to start Kaya MCP server: ${error}`);
        }
    }
    async openChatPanel() {
        // Create a webview panel for interactive chat with Kaya
        const panel = vscode.window.createWebviewPanel('kayaChat', 'Chat with Kaya', vscode.ViewColumn.Beside, {
            enableScripts: true,
            retainContextWhenHidden: true
        });
        panel.webview.html = this.getChatWebviewContent();
        // Handle messages from webview
        panel.webview.onDidReceiveMessage(async (message) => {
            if (message.command === 'chat') {
                try {
                    const response = await this.sendMCPRequest('tools/call', {
                        name: 'ask_kaya',
                        arguments: {
                            question: message.text,
                            context: this.getCurrentOrganizationalContext()?.description || 'IDE context',
                            urgency: 'no rush'
                        }
                    });
                    panel.webview.postMessage({
                        command: 'response',
                        data: response
                    });
                }
                catch (error) {
                    panel.webview.postMessage({
                        command: 'error',
                        error: error?.toString()
                    });
                }
            }
        });
    }
    getChatWebviewContent() {
        return `
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Kaya Consultant Chat</title>
    <style>
        body { 
            font-family: var(--vscode-font-family); 
            margin: 0; 
            padding: 20px; 
            background: var(--vscode-editor-background);
            color: var(--vscode-editor-foreground);
        }
        .chat-container { max-width: 800px; margin: 0 auto; }
        .message { 
            margin: 15px 0; 
            padding: 15px; 
            border-radius: 12px; 
            max-width: 85%;
            line-height: 1.5;
        }
        .user-message { 
            background: var(--vscode-button-background); 
            color: var(--vscode-button-foreground);
            margin-left: auto;
            text-align: right;
        }
        .kaya-message { 
            background: var(--vscode-input-background); 
            margin-right: auto;
            border-left: 4px solid #007acc;
        }
        .input-area { 
            position: fixed; 
            bottom: 0; 
            left: 0; 
            right: 0; 
            padding: 20px; 
            background: var(--vscode-editor-background); 
            border-top: 1px solid var(--vscode-panel-border); 
            box-shadow: 0 -2px 8px rgba(0,0,0,0.1);
        }
        .input-group { 
            display: flex; 
            gap: 10px; 
            max-width: 800px; 
            margin: 0 auto; 
        }
        input, button { 
            padding: 12px; 
            border: 1px solid var(--vscode-input-border); 
            border-radius: 6px; 
            background: var(--vscode-input-background);
            color: var(--vscode-input-foreground);
        }
        #messageInput { flex: 1; }
        button { 
            background: var(--vscode-button-background); 
            color: var(--vscode-button-foreground); 
            cursor: pointer; 
            font-weight: 500;
        }
        button:hover { 
            background: var(--vscode-button-hoverBackground); 
        }
        h1 { 
            color: var(--vscode-textLink-foreground); 
            display: flex; 
            align-items: center; 
            gap: 10px;
        }
        .messages { margin-bottom: 100px; }
        .intro { 
            background: var(--vscode-input-background); 
            padding: 20px; 
            border-radius: 8px; 
            margin: 20px 0; 
            border-left: 4px solid #28a745;
        }
        .typing { 
            opacity: 0.7; 
            font-style: italic; 
        }
    </style>
</head>
<body>
    <div class="chat-container">
        <h1>🗣️ Chat with Kaya</h1>
        <div class="intro">
            <h3>Hi! I'm Kaya, your organizational consultant.</h3>
            <p>I help with strategic decisions, capability assessments, organizational memory, and team insights. What would you like to discuss?</p>
            <p><strong>Try asking:</strong></p>
            <ul>
                <li>"How can we improve our development process?"</li>
                <li>"What should I consider for this strategic decision?"</li>
                <li>"Help me assess our team's capabilities"</li>
                <li>"What similar situations have we handled before?"</li>
            </ul>
        </div>
        <div class="messages" id="chatMessages"></div>
    </div>
    
    <div class="input-area">
        <div class="input-group">
            <input type="text" id="messageInput" placeholder="Ask Kaya about decisions, strategy, or organizational capabilities..." />
            <button onclick="sendMessage()">Ask Kaya</button>
        </div>
    </div>

    <script>
        const vscode = acquireVsCodeApi();
        
        function sendMessage() {
            const input = document.getElementById('messageInput');
            const message = input.value.trim();
            
            if (!message) return;
            
            addMessage(message, 'user');
            input.value = '';
            
            // Show typing indicator
            addMessage('Kaya is thinking...', 'kaya', true);
            
            vscode.postMessage({
                command: 'chat',
                text: message
            });
        }
        
        function addMessage(content, type, isTyping = false) {
            const messages = document.getElementById('chatMessages');
            const div = document.createElement('div');
            div.className = \`message \${type}-message\${isTyping ? ' typing' : ''}\`;
            div.innerHTML = content.replace(/\\n/g, '<br>');
            
            // Remove previous typing indicator
            if (!isTyping) {
                const typingIndicator = messages.querySelector('.typing');
                if (typingIndicator) {
                    typingIndicator.remove();
                }
            }
            
            messages.appendChild(div);
            div.scrollIntoView({ behavior: 'smooth' });
        }
        
        window.addEventListener('message', event => {
            const message = event.data;
            
            if (message.command === 'response') {
                const content = message.data.content?.[0]?.text || message.data.response || 'Sorry, I didn\\'t understand that.';
                addMessage(content, 'kaya');
            } else if (message.command === 'error') {
                addMessage(\`I encountered an error: \${message.error}\`, 'kaya');
            }
        });
        
        document.getElementById('messageInput').addEventListener('keypress', function(e) {
            if (e.key === 'Enter') {
                sendMessage();
            }
        });
        
        // Focus input on load
        document.getElementById('messageInput').focus();
    </script>
</body>
</html>`;
    }
    getCurrentOrganizationalContext() {
        const workspace = vscode.workspace.workspaceFolders?.[0];
        if (!workspace)
            return null;
        try {
            const workspaceType = this.detectProjectType(workspace.uri.fsPath);
            const complexity = this.analyzeOrganizationalContext(workspace.uri.fsPath);
            const teamIndicators = this.detectTeamIndicators(workspace.uri.fsPath);
            return {
                workspaceType,
                complexity,
                teamIndicators,
                description: `${workspaceType} project with ${complexity} complexity. Team indicators: ${teamIndicators.join(', ')}`
            };
        }
        catch (error) {
            console.error('Error analyzing organizational context:', error);
            return null;
        }
    }
    detectProjectType(workspacePath) {
        const fs = require('fs');
        const path = require('path');
        try {
            const files = fs.readdirSync(workspacePath);
            let codeFiles = 0;
            let docFiles = 0;
            let infraFiles = 0;
            for (const file of files) {
                const filePath = path.join(workspacePath, file);
                const stat = fs.statSync(filePath);
                if (stat.isFile()) {
                    const ext = path.extname(file).toLowerCase();
                    if (['.ts', '.js', '.py', '.rs', '.java', '.cpp', '.c', '.go', '.php'].includes(ext)) {
                        codeFiles++;
                    }
                    else if (['.md', '.txt', '.doc', '.docx'].includes(ext)) {
                        docFiles++;
                    }
                    else if (['.yml', '.yaml', '.dockerfile', '.tf', '.json'].includes(ext)) {
                        infraFiles++;
                    }
                }
                else if (stat.isDirectory()) {
                    if (['src', 'lib', 'app', 'components'].includes(file)) {
                        codeFiles += 3;
                    }
                    else if (['docs', 'documentation'].includes(file)) {
                        docFiles += 3;
                    }
                    else if (['deploy', 'infrastructure', 'k8s', 'helm'].includes(file)) {
                        infraFiles += 3;
                    }
                }
            }
            const total = codeFiles + docFiles + infraFiles;
            if (total === 0)
                return 'unknown';
            const codeRatio = codeFiles / total;
            const docRatio = docFiles / total;
            const infraRatio = infraFiles / total;
            if (codeRatio > 0.5)
                return 'software';
            if (docRatio > 0.5)
                return 'documentation';
            if (infraRatio > 0.5)
                return 'infrastructure';
            return 'mixed';
        }
        catch (error) {
            return 'unknown';
        }
    }
    analyzeOrganizationalContext(workspacePath) {
        const fs = require('fs');
        const path = require('path');
        try {
            let complexity = 0;
            const files = fs.readdirSync(workspacePath);
            // Check for multiple technologies
            const technologies = new Set();
            for (const file of files) {
                const ext = path.extname(file).toLowerCase();
                if (ext)
                    technologies.add(ext);
            }
            complexity += Math.min(technologies.size, 5);
            // Check directory structure depth
            const getMaxDepth = (dir, currentDepth = 0) => {
                if (currentDepth > 5)
                    return currentDepth; // Limit recursion
                try {
                    const items = fs.readdirSync(dir);
                    let maxDepth = currentDepth;
                    for (const item of items) {
                        const itemPath = path.join(dir, item);
                        const stat = fs.statSync(itemPath);
                        if (stat.isDirectory() && !item.startsWith('.') && item !== 'node_modules' && item !== 'target') {
                            const depth = getMaxDepth(itemPath, currentDepth + 1);
                            maxDepth = Math.max(maxDepth, depth);
                        }
                    }
                    return maxDepth;
                }
                catch {
                    return currentDepth;
                }
            };
            const maxDepth = getMaxDepth(workspacePath);
            complexity += Math.min(maxDepth, 5);
            // Check for configuration complexity
            const configFiles = ['package.json', 'Cargo.toml', 'docker-compose.yml', 'kubernetes', 'terraform'];
            for (const configFile of configFiles) {
                if (files.includes(configFile) || files.some((f) => f.includes(configFile))) {
                    complexity += 1;
                }
            }
            if (complexity <= 3)
                return 'simple';
            if (complexity <= 8)
                return 'moderate';
            return 'complex';
        }
        catch (error) {
            return 'moderate';
        }
    }
    detectTeamIndicators(workspacePath) {
        const fs = require('fs');
        const indicators = [];
        try {
            const files = fs.readdirSync(workspacePath);
            // Development team indicators
            if (files.includes('.git'))
                indicators.push('version-controlled');
            if (files.includes('README.md'))
                indicators.push('documented');
            if (files.some((f) => f.includes('test')))
                indicators.push('test-focused');
            if (files.includes('docker-compose.yml') || files.includes('Dockerfile'))
                indicators.push('containerized');
            if (files.includes('.github') || files.includes('.gitlab-ci.yml'))
                indicators.push('ci-cd');
            if (files.includes('package.json') || files.includes('Cargo.toml'))
                indicators.push('dependency-managed');
            // Team size indicators
            const gitDir = files.find((f) => f === '.git');
            if (gitDir) {
                try {
                    // Could check git logs for multiple contributors
                    indicators.push('collaborative');
                }
                catch {
                    // Git check failed
                }
            }
            // Project maturity indicators
            if (files.includes('CHANGELOG.md') || files.includes('HISTORY.md'))
                indicators.push('mature');
            if (files.some((f) => f.includes('deploy') || f.includes('infrastructure')))
                indicators.push('production-ready');
        }
        catch (error) {
            console.error('Error detecting team indicators:', error);
        }
        return indicators;
    }
    async sendMCPRequest(method, params) {
        return new Promise((resolve, reject) => {
            if (!this.mcpProcess) {
                reject(new Error('MCP server not running'));
                return;
            }
            const request = {
                jsonrpc: '2.0',
                id: Date.now(),
                method,
                params
            };
            let responseData = '';
            const onData = (data) => {
                responseData += data.toString();
                try {
                    const response = JSON.parse(responseData);
                    this.mcpProcess?.stdout?.off('data', onData);
                    resolve(response);
                }
                catch {
                    // Continue collecting data
                }
            };
            this.mcpProcess.stdout?.on('data', onData);
            this.mcpProcess.stdin?.write(JSON.stringify(request) + '\n');
            setTimeout(() => {
                this.mcpProcess?.stdout?.off('data', onData);
                reject(new Error('Request timeout'));
            }, 10000);
        });
    }
    async askKaya() {
        const question = await vscode.window.showInputBox({
            prompt: 'What would you like to ask Kaya about organizational strategy or capabilities?',
            placeHolder: 'e.g., How should we prioritize our next quarter\'s development efforts?'
        });
        if (!question)
            return;
        try {
            const context = this.getCurrentOrganizationalContext();
            const response = await this.sendMCPRequest('tools/call', {
                name: 'ask_kaya',
                arguments: {
                    question,
                    context: context?.description || 'General organizational context',
                    urgency: 'normal'
                }
            });
            const answer = response.result?.content?.[0]?.text || response.result?.response || 'No response received';
            vscode.window.showInformationMessage(`Kaya says: ${answer.substring(0, 200)}${answer.length > 200 ? '...' : ''}`, 'Show Full Response').then(selection => {
                if (selection === 'Show Full Response') {
                    const panel = vscode.window.createWebviewPanel('kayaResponse', 'Kaya\'s Response', vscode.ViewColumn.Beside, { enableScripts: false });
                    panel.webview.html = `
                        <html>
                        <body style="font-family: var(--vscode-font-family); padding: 20px; line-height: 1.6;">
                            <h2>🗣️ Kaya's Response</h2>
                            <div style="background: var(--vscode-editor-background); padding: 15px; border-radius: 5px; border-left: 4px solid #007acc;">
                                ${answer.replace(/\n/g, '<br>')}
                            </div>
                        </body>
                        </html>
                    `;
                }
            });
        }
        catch (error) {
            vscode.window.showErrorMessage(`Failed to get response from Kaya: ${error}`);
        }
    }
    async getTeamInsights() {
        try {
            const context = this.getCurrentOrganizationalContext();
            const response = await this.sendMCPRequest('tools/call', {
                name: 'kaya_team',
                arguments: {
                    department: 'all',
                    query: 'current team insights and recommendations'
                }
            });
            const insights = response.result?.content?.[0]?.text || response.result?.response || 'No insights available';
            const panel = vscode.window.createWebviewPanel('teamInsights', 'Team Insights from Kaya', vscode.ViewColumn.Beside, { enableScripts: false });
            panel.webview.html = `
                <html>
                <body style="font-family: var(--vscode-font-family); padding: 20px; line-height: 1.6;">
                    <h2>👥 Team Insights</h2>
                    <div style="background: var(--vscode-editor-background); padding: 15px; border-radius: 5px;">
                        <h3>Current Context:</h3>
                        <p>${context?.description || 'No context available'}</p>
                        <h3>Kaya's Insights:</h3>
                        <div style="border-left: 4px solid #28a745; padding-left: 15px;">
                            ${insights.replace(/\n/g, '<br>')}
                        </div>
                    </div>
                </body>
                </html>
            `;
        }
        catch (error) {
            vscode.window.showErrorMessage(`Failed to get team insights: ${error}`);
        }
    }
    async assessCapabilities() {
        try {
            const context = this.getCurrentOrganizationalContext();
            const response = await this.sendMCPRequest('tools/call', {
                name: 'kaya_insights',
                arguments: {
                    domain: 'organizational capabilities',
                    focus: context?.workspaceType || 'general',
                    timeframe: 'current'
                }
            });
            const assessment = response.result?.content?.[0]?.text || response.result?.response || 'No assessment available';
            const panel = vscode.window.createWebviewPanel('capabilityAssessment', 'Capability Assessment from Kaya', vscode.ViewColumn.Beside, { enableScripts: false });
            panel.webview.html = `
                <html>
                <body style="font-family: var(--vscode-font-family); padding: 20px; line-height: 1.6;">
                    <h2>⚡ Capability Assessment</h2>
                    <div style="background: var(--vscode-editor-background); padding: 15px; border-radius: 5px;">
                        <h3>Project Analysis:</h3>
                        <ul>
                            <li><strong>Type:</strong> ${context?.workspaceType || 'Unknown'}</li>
                            <li><strong>Complexity:</strong> ${context?.complexity || 'Unknown'}</li>
                            <li><strong>Team Indicators:</strong> ${context?.teamIndicators.join(', ') || 'None detected'}</li>
                        </ul>
                        <h3>Kaya's Assessment:</h3>
                        <div style="border-left: 4px solid #ffc107; padding-left: 15px;">
                            ${assessment.replace(/\n/g, '<br>')}
                        </div>
                    </div>
                </body>
                </html>
            `;
        }
        catch (error) {
            vscode.window.showErrorMessage(`Failed to assess capabilities: ${error}`);
        }
    }
    async checkOrganizationalMemory() {
        try {
            const response = await this.sendMCPRequest('tools/call', {
                name: 'kaya_memory',
                arguments: {
                    query: 'recent organizational decisions and patterns',
                    timeframe: 'last_6_months',
                    include_context: true
                }
            });
            const memory = response.result?.content?.[0]?.text || response.result?.response || 'No organizational memory available';
            const panel = vscode.window.createWebviewPanel('organizationalMemory', 'Organizational Memory from Kaya', vscode.ViewColumn.Beside, { enableScripts: false });
            panel.webview.html = `
                <html>
                <body style="font-family: var(--vscode-font-family); padding: 20px; line-height: 1.6;">
                    <h2>🧠 Organizational Memory</h2>
                    <div style="background: var(--vscode-editor-background); padding: 15px; border-radius: 5px;">
                        <h3>Recent Decisions & Patterns:</h3>
                        <div style="border-left: 4px solid #dc3545; padding-left: 15px;">
                            ${memory.replace(/\n/g, '<br>')}
                        </div>
                    </div>
                </body>
                </html>
            `;
        }
        catch (error) {
            vscode.window.showErrorMessage(`Failed to access organizational memory: ${error}`);
        }
    }
    dispose() {
        if (this.mcpProcess) {
            this.mcpProcess.kill();
        }
        this.statusBarItem.dispose();
    }
}
function activate(context) {
    const extension = new KayaExtension(context);
    // Register commands
    context.subscriptions.push(vscode.commands.registerCommand('kaya.start', () => extension.startMCPServer()), vscode.commands.registerCommand('kaya.askKaya', () => extension.askKaya()), vscode.commands.registerCommand('kaya.teamInsights', () => extension.getTeamInsights()), vscode.commands.registerCommand('kaya.capabilityAssessment', () => extension.assessCapabilities()), vscode.commands.registerCommand('kaya.organizationalMemory', () => extension.checkOrganizationalMemory()), vscode.commands.registerCommand('kaya.openChat', () => extension.openChatPanel()));
    // Auto-start MCP server
    extension.startMCPServer();
    return extension;
}
function deactivate() {
    // Cleanup will be handled by dispose()
}
//# sourceMappingURL=extension.js.map