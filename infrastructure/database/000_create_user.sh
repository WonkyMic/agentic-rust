#!/bin/bash
# Database initialization with environment-based credentials
# This script is executed by the PostgreSQL Docker container on startup

set -e

# Create the agentic user with password from environment
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" <<-EOSQL
    -- Create the agentic user if it doesn't exist
    DO \$\$
    BEGIN
        IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'agentic') THEN
            CREATE USER agentic WITH PASSWORD '${POSTGRES_PASSWORD}';
        END IF;
    END
    \$\$;

    -- Grant permissions to the agentic user
    GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO agentic;
    GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO agentic;
    GRANT ALL PRIVILEGES ON ALL FUNCTIONS IN SCHEMA public TO agentic;
    
    -- Grant usage on schema
    GRANT USAGE ON SCHEMA public TO agentic;
    
    -- Grant permission to create tables
    GRANT CREATE ON SCHEMA public TO agentic;
    
    -- Set default privileges for future objects
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL PRIVILEGES ON TABLES TO agentic;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL PRIVILEGES ON SEQUENCES TO agentic;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL PRIVILEGES ON FUNCTIONS TO agentic;
EOSQL

echo "✅ Database user 'agentic' created successfully with environment-based credentials"
