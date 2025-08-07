#!/bin/bash

# Main test runner - wrapper for the unified test script
# Usage: ./test.sh [quick|simple|full]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
UNIFIED_SCRIPT="$SCRIPT_DIR/test/test_unified.sh"

case "${1:-full}" in
    "quick"|"q")
        echo "🚀 Running quick tests..."
        bash "$UNIFIED_SCRIPT" --quick
        ;;
    "simple"|"s")
        echo "🧪 Running simple tests..."
        bash "$UNIFIED_SCRIPT" --simple
        ;;
    "full"|"f"|"")
        echo "🎯 Running full test suite..."
        bash "$UNIFIED_SCRIPT" --full
        ;;
    "help"|"h"|"--help")
        echo "Test Runner for Agentic Organization"
        echo ""
        echo "Usage: $0 [MODE]"
        echo ""
        echo "Modes:"
        echo "  quick, q    - Quick smoke tests (fastest)"
        echo "  simple, s   - Core functionality tests"
        echo "  full, f     - Comprehensive test suite (default)"
        echo "  help, h     - Show this help"
        echo ""
        echo "Examples:"
        echo "  $0          # Run full test suite"
        echo "  $0 quick    # Quick validation"
        echo "  $0 simple   # Development testing"
        ;;
    *)
        echo "Unknown test mode: $1"
        echo "Use '$0 help' for usage information"
        exit 1
        ;;
esac
