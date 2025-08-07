#!/bin/bash
# Configuration Setup Script
# Helps initialize secure configuration files for the Agentic Financial AI system

set -e

echo "🔧 Agentic Financial AI - Configuration Setup"
echo "============================================="

# Create config directory if it doesn't exist
mkdir -p config

# Function to generate secure passwords
generate_password() {
    if command -v openssl >/dev/null 2>&1; then
        openssl rand -base64 32 | tr -d "=+/" | cut -c1-32
    else
        # Fallback if openssl is not available
        cat /dev/urandom | tr -dc 'a-zA-Z0-9' | fold -w 32 | head -n 1
    fi
}

# Function to generate hex keys
generate_hex_key() {
    if command -v openssl >/dev/null 2>&1; then
        openssl rand -hex 32
    else
        # Fallback if openssl is not available
        cat /dev/urandom | tr -dc 'a-f0-9' | fold -w 64 | head -n 1
    fi
}

# Check if secrets.toml already exists
if [ -f "config/secrets.toml" ]; then
    echo "⚠️  config/secrets.toml already exists!"
    read -p "Do you want to overwrite it? (y/N): " confirm
    if [[ ! $confirm =~ ^[Yy]$ ]]; then
        echo "Setup cancelled."
        exit 0
    fi
fi

# Generate secure passwords
echo "🔐 Generating secure credentials..."
POSTGRES_PASSWORD=$(generate_password)
GRAFANA_PASSWORD=$(generate_password)
JWT_SECRET=$(generate_hex_key)
ENCRYPTION_KEY=$(generate_password)

# Get user input for required configurations
echo ""
echo "📝 Please provide the following information:"

# Database configuration
read -p "PostgreSQL host [localhost]: " POSTGRES_HOST
POSTGRES_HOST=${POSTGRES_HOST:-localhost}

read -p "PostgreSQL port [5432]: " POSTGRES_PORT
POSTGRES_PORT=${POSTGRES_PORT:-5432}

read -p "PostgreSQL database name [agentic_org]: " POSTGRES_DB
POSTGRES_DB=${POSTGRES_DB:-agentic_org}

read -p "PostgreSQL username [agentic]: " POSTGRES_USER
POSTGRES_USER=${POSTGRES_USER:-agentic}

# Application configuration
read -p "Application port [8080]: " APP_PORT
APP_PORT=${APP_PORT:-8080}

# MCP Server configuration
read -p "MCP Server executable path [./target/release/agentic-mcp-server]: " MCP_SERVER_PATH
MCP_SERVER_PATH=${MCP_SERVER_PATH:-./target/release/agentic-mcp-server}

read -p "Claude Desktop config path [./claude_desktop_config.json]: " CLAUDE_CONFIG_PATH
CLAUDE_CONFIG_PATH=${CLAUDE_CONFIG_PATH:-./claude_desktop_config.json}

# Cluster configuration (optional)
read -p "Pi1 host (for cluster deployment) [localhost]: " PI1_HOST
PI1_HOST=${PI1_HOST:-localhost}

read -p "Pi2 host (for cluster deployment) [localhost]: " PI2_HOST
PI2_HOST=${PI2_HOST:-localhost}

read -p "GPU host (for cluster deployment) [localhost]: " GPU_HOST
GPU_HOST=${GPU_HOST:-localhost}

# Create the secrets.toml file
cat > config/secrets.toml << EOF
# Secrets Configuration for Agentic Financial AI
# ⚠️  DO NOT COMMIT THIS FILE TO GIT ⚠️
# Generated on $(date)

[database]
postgres_host = "${POSTGRES_HOST}"
postgres_port = ${POSTGRES_PORT}
postgres_db = "${POSTGRES_DB}"
postgres_user = "${POSTGRES_USER}"
postgres_password = "${POSTGRES_PASSWORD}"

[application]
app_port = ${APP_PORT}
rust_log = "info"

[mcp]
server_executable = "${MCP_SERVER_PATH}"
log_level = "info"
claude_config_path = "${CLAUDE_CONFIG_PATH}"

[cluster]
pi1_host = "${PI1_HOST}"
pi2_host = "${PI2_HOST}"
gpu_host = "${GPU_HOST}"
grafana_password = "${GRAFANA_PASSWORD}"

[security]
jwt_secret = "${JWT_SECRET}"
encryption_key = "${ENCRYPTION_KEY}"
EOF

# Also update .env if it exists or create it
if [ -f ".env" ]; then
    echo ""
    read -p "Update .env file with new credentials? (Y/n): " update_env
    if [[ ! $update_env =~ ^[Nn]$ ]]; then
        sed -i.bak "s/POSTGRES_PASSWORD=.*/POSTGRES_PASSWORD=${POSTGRES_PASSWORD}/" .env
        echo "✅ Updated .env file"
    fi
else
    echo "📝 Creating .env file for Docker Compose..."
    cp .env.example .env
    sed -i.bak "s/your_secure_password_here/${POSTGRES_PASSWORD}/g" .env
    sed -i.bak "s/your_grafana_password_here/${GRAFANA_PASSWORD}/g" .env
    rm .env.bak 2>/dev/null || true
fi

echo ""
echo "✅ Configuration setup complete!"
echo ""
echo "📁 Created files:"
echo "   - config/secrets.toml (⚠️  keep secure!)"
if [ -f ".env" ]; then
    echo "   - .env (⚠️  keep secure!)"
fi
echo ""
echo "🔐 Generated credentials:"
echo "   - PostgreSQL password: ${POSTGRES_PASSWORD}"
echo "   - Grafana password: ${GRAFANA_PASSWORD}"
echo ""
echo "⚠️  IMPORTANT: Keep these credentials secure and do not commit them to Git!"
echo "📖 See config/README.md for more information on configuration management."
