#!/bin/bash

# Agentic Rust Project Setup Script
# This script creates the complete directory structure and builds the project

set -e  # Exit on any error

echo "🚀 Setting up Agentic Rust Project..."

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Please run this script from the agentic-rust root directory"
    echo "   Make sure you have copied all the files from the artifacts first!"
    exit 1
fi

# Create all necessary directories
echo "📁 Creating directory structure..."

mkdir -p core/src/types
mkdir -p core/src/traits
mkdir -p core/src/state
mkdir -p core/src/decision
mkdir -p orchestrator/src
mkdir -p departments/statistics/src
mkdir -p cli/src
mkdir -p docs

echo "✅ Directory structure created"

# Check if all required files exist
echo "🔍 Checking for required files..."

REQUIRED_FILES=(
    "Cargo.toml"
    "core/Cargo.toml"
    "core/src/lib.rs"
    "orchestrator/Cargo.toml"
    "orchestrator/src/lib.rs"
    "departments/statistics/Cargo.toml"
    "departments/statistics/src/lib.rs"
    "cli/Cargo.toml"
    "cli/src/main.rs"
    "docs/README.md"
    "docs/foundational_conversation.md"
)

MISSING_FILES=()

for file in "${REQUIRED_FILES[@]}"; do
    if [ ! -f "$file" ]; then
        MISSING_FILES+=("$file")
    fi
done

if [ ${#MISSING_FILES[@]} -ne 0 ]; then
    echo "❌ Missing required files:"
    for file in "${MISSING_FILES[@]}"; do
        echo "   - $file"
    done
    echo ""
    echo "Please copy all files from the artifacts before running this script."
    exit 1
fi

echo "✅ All required files found"

# Check Rust installation
echo "🦀 Checking Rust installation..."

if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo not found. Please install Rust from https://rustup.rs/"
    exit 1
fi

RUST_VERSION=$(rustc --version)
echo "✅ Found: $RUST_VERSION"

# Build the project
echo "🔨 Building project..."

if cargo build; then
    echo "✅ Build successful!"
else
    echo "❌ Build failed. Please check the error messages above."
    exit 1
fi

# Run basic tests
echo "🧪 Running basic validation..."

if cargo check; then
    echo "✅ Code validation passed"
else
    echo "❌ Code validation failed"
    exit 1
fi

# Try to run the CLI
echo "🎯 Testing CLI..."

if cargo run --bin agentic -- --help > /dev/null 2>&1; then
    echo "✅ CLI is working"
else
    echo "❌ CLI test failed"
    exit 1
fi

echo ""
echo "🎉 Setup Complete!"
echo ""
echo "Your Agentic Organization is ready to use!"
echo ""
echo "Next steps:"
echo "1. Initialize: cargo run --bin agentic init"
echo "2. Start:      cargo run --bin agentic start --interactive"
echo "3. Status:     cargo run --bin agentic status"
echo ""
echo "Or try the interactive mode directly:"
echo "cargo run --bin agentic interactive"
echo ""
echo "Happy organizing! 🤖"