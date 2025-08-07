#!/bin/bash

# MCP Server Docker Wrapper Script
# This script connects Claude Desktop to the containerized MCP server

set -e

# Configuration
CONTAINER_NAME="agentic-rust-mcp-server-1"
MCP_BINARY="agentic-mcp-server"

# Function to check if container is running
check_container() {
    if ! docker ps --format "table {{.Names}}" | grep -q "^${CONTAINER_NAME}$"; then
        echo "Error: Container ${CONTAINER_NAME} is not running" >&2
        echo "Please start the Docker stack first:" >&2
        echo "  cd /c/devnull/rust/agentic-rust" >&2
        echo "  docker-compose up -d" >&2
        exit 1
    fi
}

# Function to check if MCP binary exists in container
check_binary() {
    if ! docker exec "${CONTAINER_NAME}" which "${MCP_BINARY}" > /dev/null 2>&1; then
        echo "Error: ${MCP_BINARY} not found in container ${CONTAINER_NAME}" >&2
        exit 1
    fi
}

# Main execution
main() {
    # Check prerequisites
    check_container
    check_binary
    
    # Execute MCP server in container with stdin/stdout forwarding
    exec docker exec -i "${CONTAINER_NAME}" "${MCP_BINARY}"
}

# Run main function
main "$@"
