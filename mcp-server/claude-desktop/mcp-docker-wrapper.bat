@echo off
REM MCP Server Docker Wrapper Script for Windows
REM This script connects Claude Desktop to the containerized MCP server

setlocal enabledelayedexpansion

REM Configuration
set CONTAINER_NAME=agentic-rust-mcp-server-1
set MCP_BINARY=agentic-mcp-server

REM Function to check if container is running
docker ps --format "table {{.Names}}" | findstr /R "^%CONTAINER_NAME%$" >nul 2>&1
if errorlevel 1 (
    echo Error: Container %CONTAINER_NAME% is not running >&2
    echo Please start the Docker stack first: >&2
    echo   cd /c/devnull/rust/agentic-rust >&2
    echo   docker-compose up -d >&2
    exit /b 1
)

REM Function to check if MCP binary exists in container
docker exec %CONTAINER_NAME% which %MCP_BINARY% >nul 2>&1
if errorlevel 1 (
    echo Error: %MCP_BINARY% not found in container %CONTAINER_NAME% >&2
    exit /b 1
)

REM Execute MCP server in container with stdin/stdout forwarding
docker exec -i %CONTAINER_NAME% %MCP_BINARY%
