#!/bin/bash

# Kaya Library Setup Script
# This script sets up the PostgreSQL database and configuration for the Kaya Library Department

set -e

echo "🚀 Setting up Kaya Library Department..."

# Check if PostgreSQL is installed
if ! command -v psql &> /dev/null; then
    echo "❌ PostgreSQL is not installed. Please install PostgreSQL first."
    echo "   Ubuntu/Debian: sudo apt-get install postgresql postgresql-contrib"
    echo "   macOS: brew install postgresql"
    echo "   Windows: Download from https://www.postgresql.org/download/windows/"
    exit 1
fi

# Check if pgvector extension is available
echo "🔍 Checking for pgvector extension..."
if ! psql -U postgres -c "SELECT * FROM pg_available_extensions WHERE name = 'vector';" &> /dev/null; then
    echo "⚠️  pgvector extension not found. Installing..."
    
    # Try to install pgvector
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        sudo apt-get update
        sudo apt-get install postgresql-14-pgvector
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        brew install pgvector
    else
        echo "❌ Please install pgvector manually:"
        echo "   Visit: https://github.com/pgvector/pgvector"
        exit 1
    fi
fi

# Create config directory
echo "📁 Creating configuration directory..."
mkdir -p config

# Create database configuration template if it doesn't exist
if [ ! -f "config/database-config.template.json" ]; then
    echo "📄 Creating database configuration template..."
    cat > config/database-config.template.json << 'EOF'
{
  "host": "localhost",
  "port": 5432,
  "database": "kaya_library",
  "username": "kaya",
  "password": "your_secure_password_here",
  "max_connections": 10,
  "min_connections": 1
}
EOF
fi

# Prompt for database configuration if not exists
if [ ! -f "config/database-config.json" ]; then
    echo "⚙️  Setting up database configuration..."
    echo "Please provide your PostgreSQL connection details:"
    
    read -p "Database host [localhost]: " DB_HOST
    DB_HOST=${DB_HOST:-localhost}
    
    read -p "Database port [5432]: " DB_PORT
    DB_PORT=${DB_PORT:-5432}
    
    read -p "Database name [kaya_library]: " DB_NAME
    DB_NAME=${DB_NAME:-kaya_library}
    
    read -p "Username [kaya]: " DB_USER
    DB_USER=${DB_USER:-kaya}
    
    read -s -p "Password: " DB_PASSWORD
    echo
    
    if [ -z "$DB_PASSWORD" ]; then
        echo "❌ Password cannot be empty"
        exit 1
    fi
    
    # Create database configuration
    cat > config/database-config.json << EOF
{
  "host": "$DB_HOST",
  "port": $DB_PORT,
  "database": "$DB_NAME",
  "username": "$DB_USER",
  "password": "$DB_PASSWORD",
  "max_connections": 10,
  "min_connections": 1
}
EOF
    
    echo "✅ Database configuration saved to config/database-config.json"
fi

# Load configuration
DB_CONFIG=$(cat config/database-config.json)
DB_HOST=$(echo $DB_CONFIG | jq -r '.host')
DB_PORT=$(echo $DB_CONFIG | jq -r '.port')
DB_NAME=$(echo $DB_CONFIG | jq -r '.database')
DB_USER=$(echo $DB_CONFIG | jq -r '.username')
DB_PASSWORD=$(echo $DB_CONFIG | jq -r '.password')

# Test connection to PostgreSQL server
echo "🔗 Testing connection to PostgreSQL server..."
if ! PGPASSWORD=$DB_PASSWORD psql -h $DB_HOST -p $DB_PORT -U $DB_USER -d postgres -c "SELECT 1;" &> /dev/null; then
    echo "❌ Cannot connect to PostgreSQL server. Please check your configuration."
    echo "   Host: $DB_HOST"
    echo "   Port: $DB_PORT"
    echo "   User: $DB_USER"
    echo "   Make sure PostgreSQL is running and the user has proper permissions."
    exit 1
fi

# Create database if it doesn't exist
echo "🗄️  Creating database '$DB_NAME' if it doesn't exist..."
PGPASSWORD=$DB_PASSWORD createdb -h $DB_HOST -p $DB_PORT -U $DB_USER $DB_NAME 2>/dev/null || echo "Database already exists"

# Create user if it doesn't exist
echo "👤 Creating user '$DB_USER' if it doesn't exist..."
PGPASSWORD=$DB_PASSWORD psql -h $DB_HOST -p $DB_PORT -U postgres -c "CREATE USER $DB_USER WITH PASSWORD '$DB_PASSWORD';" 2>/dev/null || echo "User already exists"

# Grant permissions
echo "🔐 Granting permissions..."
PGPASSWORD=$DB_PASSWORD psql -h $DB_HOST -p $DB_PORT -U postgres -c "GRANT ALL PRIVILEGES ON DATABASE $DB_NAME TO $DB_USER;"
PGPASSWORD=$DB_PASSWORD psql -h $DB_HOST -p $DB_PORT -U postgres -d $DB_NAME -c "CREATE EXTENSION IF NOT EXISTS vector;"
PGPASSWORD=$DB_PASSWORD psql -h $DB_HOST -p $DB_PORT -U postgres -d $DB_NAME -c "GRANT ALL ON SCHEMA public TO $DB_USER;"

# Build the library department
echo "🔨 Building Kaya Library Department..."
cargo build --release -p agentic-library

echo "✅ Kaya Library Department setup complete!"
echo ""
echo "📋 Setup Summary:"
echo "   Database: $DB_NAME"
echo "   Host: $DB_HOST:$DB_PORT"
echo "   User: $DB_USER"
echo "   Config: config/database-config.json"
echo ""
echo "🚀 You can now use the Kaya Library Department!"
echo "   The database will be automatically migrated on first use."
echo ""
echo "⚠️  Important: config/database-config.json contains sensitive information"
echo "   and is excluded from version control."
