import * as vscode from 'vscode';
export declare class AgenticExtension {
    private context;
    private mcpProcess;
    private statusBarItem;
    private requestId;
    constructor(context: vscode.ExtensionContext);
    activate(): Promise<void>;
    private registerCommands;
    private startMCPServer;
    private sendMCPRequest;
    private openChat;
    private getCurrentContext;
    private showChatResponse;
    private formatChatResponse;
    private showIDESuggestions;
    private showFireStatus;
    private getFireStatusWebviewContent;
    private updateStatusBar;
    private updateFinances;
    private openChatPanel;
    private getChatWebviewContent;
    dispose(): void;
}
export declare function activate(context: vscode.ExtensionContext): void;
export declare function deactivate(): void;
//# sourceMappingURL=extension.d.ts.map