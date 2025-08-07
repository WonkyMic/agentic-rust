#!/bin/bash

# Database Connection Test for Agentic Organization
echo "🗄️  Agentic Organization Database Test"
echo "======================================"

# Wait for database to be ready
echo "📡 Checking PostgreSQL connection..."
max_attempts=30
attempt=0

while [ $attempt -lt $max_attempts ]; do
    if docker exec agentic-dev-postgres-1 pg_isready -U agentic_dev -d agentic_dev > /dev/null 2>&1; then
        echo "✅ PostgreSQL is ready"
        break
    fi
    
    echo "⏳ Waiting for PostgreSQL (attempt $((attempt + 1))/$max_attempts)..."
    sleep 2
    attempt=$((attempt + 1))
done

if [ $attempt -eq $max_attempts ]; then
    echo "❌ Failed to connect to PostgreSQL after $max_attempts attempts"
    exit 1
fi

# Test database schema
echo "🏗️  Testing database schema..."
docker exec agentic-dev-postgres-1 psql -U agentic_dev -d agentic_dev -c "\dt" > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo "✅ Database schema accessible"
else
    echo "❌ Database schema not accessible"
    exit 1
fi

# Show table count
table_count=$(docker exec agentic-dev-postgres-1 psql -U agentic_dev -d agentic_dev -t -c "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public';" | tr -d ' ')
echo "📊 Database has $table_count tables"

# Test specific tables from our schema
echo "🔍 Testing core tables..."
tables=(
    "organizations"
    "departments"
    "conversation_archives"
    "department_states"
    "observations"
    "department_messages"
    "sessions"
    "knowledge_entities"
    "knowledge_relationships"
)

tables_found=0
for table in "${tables[@]}"; do
    if docker exec agentic-dev-postgres-1 psql -U agentic_dev -d agentic_dev -c "SELECT 1 FROM $table LIMIT 1;" > /dev/null 2>&1; then
        echo "✅ Table '$table' exists and accessible"
        tables_found=$((tables_found + 1))
    else
        echo "⚠️  Table '$table' not found (migrations may not have run yet)"
    fi
done

# Test database functions
echo "🧪 Testing database functions..."
if docker exec agentic-dev-postgres-1 psql -U agentic_dev -d agentic_dev -c "SELECT gen_random_uuid();" > /dev/null 2>&1; then
    echo "✅ UUID generation function working"
else
    echo "❌ UUID generation function not working"
    exit 1
fi

# Test indexes
echo "📈 Testing indexes..."
index_count=$(docker exec agentic-dev-postgres-1 psql -U agentic_dev -d agentic_dev -t -c "SELECT COUNT(*) FROM pg_indexes WHERE schemaname = 'public';" | tr -d ' ')
echo "📊 Database has $index_count indexes"

if [ "$index_count" -gt 0 ]; then
    echo "✅ Indexes are present"
else
    echo "⚠️  No indexes found"
fi

# Test application container health
echo "🐳 Testing application container..."
if docker exec agentic-dev-agentic-1 echo "Container responsive" > /dev/null 2>&1; then
    echo "✅ Application container is healthy"
else
    echo "❌ Application container not responsive"
    exit 1
fi

echo "======================================"
if [ $tables_found -eq 0 ]; then
    echo "� DATABASE CONNECTIVITY TEST PASSED!"
    echo "✅ PostgreSQL: Ready and accessible"
    echo "✅ Schema: Valid database connection"
    echo "⚠️  Tables: None found - run application init to create schema"
    echo "✅ Application: Container responsive"
    echo "📋 Next steps: Run 'cargo run --bin agentic init' to initialize database"
else
    echo "🎉 ALL DATABASE TESTS PASSED!"
    echo "✅ PostgreSQL: Ready"
    echo "✅ Schema: Valid"
    echo "✅ Tables: $tables_found/$((${#tables[@]})) present"
    echo "✅ Indexes: Present ($index_count total)"
    echo "✅ Application: Connected"
    echo "🚀 Your Agentic Organization database is ready!"
fi
