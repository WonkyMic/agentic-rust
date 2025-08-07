#!/bin/bash

# Install the Kaya VS Code Extension
echo "🗣️ Installing Kaya Extension for VS Code..."

cd "$(dirname "$0")"

# Compile the extension
echo "📦 Compiling TypeScript..."
npm run compile

if [ $? -eq 0 ]; then
    echo "✅ Compilation successful!"
    
    # Package the extension (optional - for testing we can just link it)
    echo "🔗 To install this extension in VS Code:"
    echo "1. Open VS Code"
    echo "2. Press Ctrl+Shift+P (Cmd+Shift+P on Mac)"
    echo "3. Type 'Developer: Install Extension from Location'"
    echo "4. Select this folder: $(pwd)"
    echo ""
    echo "Or copy this path to use:"
    echo "$(pwd)"
    echo ""
    echo "🗣️ Kaya extension is ready to install!"
    echo ""
    echo "Available commands after installation:"
    echo "- Kaya: Start Kaya Consultant"
    echo "- Kaya: Ask Kaya a Question"
    echo "- Kaya: Get Team Insights from Kaya"
    echo "- Kaya: Assess Organizational Capabilities"
    echo "- Kaya: Check Organizational Memory"
    echo "- Kaya: Chat with Kaya (Interactive)"
    echo ""
    echo "Look for the 🗣️ Kaya icon in your VS Code status bar!"
else
    echo "❌ Compilation failed!"
    exit 1
fi
