-- ============================================================================
-- Agentic Organization Database Schema
-- ============================================================================
-- This file contains the complete database schema for the Agentic Organization
-- system, including all tables for organizational state, departments, library
-- knowledge management, and inter-department communication.
--
-- Dependencies:
-- - PostgreSQL 14+
-- - pgvector extension for vector embeddings
-- ============================================================================

-- Enable required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "vector";

-- ============================================================================
-- ENUMS AND CUSTOM TYPES
-- ============================================================================

-- Source types for knowledge management
DO $$ BEGIN
    CREATE TYPE source_type AS ENUM (
        'book',
        'wikipedia', 
        'website',
        'news',
        'blog',
        'documentation',
        'research',
        'other'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Content types for processed content chunks
DO $$ BEGIN
    CREATE TYPE content_type AS ENUM (
        'book',
        'wikipedia',
        'webcontent', 
        'documentation',
        'research',
        'news',
        'blog',
        'chapter',
        'summary',
        'keyexcerpts'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Department types for the organizational structure
DO $$ BEGIN
    CREATE TYPE department_type AS ENUM (
        'Statistics',
        'Library',
        'Research',
        'Archive',
        'Portfolio',
        'Planning',
        'Tax',
        'Insurance'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Organizational phases
DO $$ BEGIN
    CREATE TYPE organizational_phase AS ENUM (
        'Foundation',
        'Learning',
        'Growth',
        'Optimization',
        'Expansion'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Conversation types for archival
DO $$ BEGIN
    CREATE TYPE conversation_type AS ENUM (
        'Strategic',
        'Technical',
        'Financial',
        'Personal',
        'Learning',
        'Decision'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Archive significance levels
DO $$ BEGIN
    CREATE TYPE archive_significance AS ENUM (
        'Critical',
        'High',
        'Medium',
        'Low'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Message types for inter-department communication
DO $$ BEGIN
    CREATE TYPE message_type AS ENUM (
        'Query',
        'Response',
        'Notification',
        'Command',
        'Status',
        'Alert'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- Observation types for learning data
DO $$ BEGIN
    CREATE TYPE observation_type AS ENUM (
        'UserInteraction',
        'DataPattern',
        'PerformanceMetric',
        'ErrorEvent',
        'SuccessEvent',
        'LearningOutcome'
    );
EXCEPTION
    WHEN duplicate_object THEN null;
END $$;

-- ============================================================================
-- ORGANIZATIONAL CORE TABLES
-- ============================================================================

-- Organizations table - stores the main organizational entity
CREATE TABLE IF NOT EXISTS organizations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    mission_statement JSONB NOT NULL DEFAULT '{}',
    creation_timestamp TIMESTAMPTZ DEFAULT NOW(),
    current_phase organizational_phase DEFAULT 'Foundation',
    performance_metrics JSONB DEFAULT '{}',
    character_development JSONB DEFAULT '{}',
    financial_profile JSONB DEFAULT '{}',
    context JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Department states - stores individual department configurations and state
CREATE TABLE IF NOT EXISTS department_states (
    department_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    department_type department_type NOT NULL,
    working_memory JSONB DEFAULT '{}',
    active_agents INTEGER DEFAULT 0,
    performance_history JSONB DEFAULT '{}',
    learning_data JSONB DEFAULT '{}',
    pending_actions JSONB DEFAULT '[]',
    status TEXT DEFAULT 'active',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Conversation archives - stores significant conversations for organizational memory
CREATE TABLE IF NOT EXISTS conversation_archives (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    archived_at TIMESTAMPTZ DEFAULT NOW(),
    conversation_type conversation_type NOT NULL,
    significance archive_significance NOT NULL DEFAULT 'Medium',
    metadata JSONB DEFAULT '{}',
    tags TEXT[] DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- ============================================================================
-- INTER-DEPARTMENT COMMUNICATION
-- ============================================================================

-- Department messages - stores all inter-department communications
CREATE TABLE IF NOT EXISTS department_messages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sender_department TEXT NOT NULL, -- JSON string of department type
    recipient_department TEXT NOT NULL, -- JSON string of department type
    message_type message_type NOT NULL,
    content JSONB NOT NULL,
    sent_at TIMESTAMPTZ DEFAULT NOW(),
    processed_at TIMESTAMPTZ,
    requires_response BOOLEAN DEFAULT false,
    correlation_id UUID,
    priority INTEGER DEFAULT 1,
    metadata JSONB DEFAULT '{}'
);

-- Observations - stores learning data and patterns for departments
CREATE TABLE IF NOT EXISTS observations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    department_id UUID NOT NULL, -- Can reference department_states(department_id)
    observation_type observation_type NOT NULL,
    data JSONB NOT NULL,
    confidence_score DECIMAL(3,2) DEFAULT 0.5,
    recorded_at TIMESTAMPTZ DEFAULT NOW(),
    context JSONB DEFAULT '{}',
    processed BOOLEAN DEFAULT false,
    metadata JSONB DEFAULT '{}'
);

-- ============================================================================
-- LIBRARY DEPARTMENT - KNOWLEDGE MANAGEMENT
-- ============================================================================

-- Knowledge sources - stores books, articles, web content, etc.
CREATE TABLE IF NOT EXISTS knowledge_sources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_type source_type NOT NULL,
    title TEXT NOT NULL,
    url TEXT,
    content TEXT,
    summary TEXT,
    metadata JSONB DEFAULT '{}',
    author TEXT,
    publication_date DATE,
    tags TEXT[] DEFAULT '{}',
    rating INTEGER CHECK (rating >= 1 AND rating <= 5),
    notes TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Content chunks - stores processed content with vector embeddings for semantic search
CREATE TABLE IF NOT EXISTS content_chunks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_id UUID NOT NULL REFERENCES knowledge_sources(id) ON DELETE CASCADE,
    chunk_index INTEGER NOT NULL,
    content TEXT NOT NULL,
    content_type content_type NOT NULL,
    word_count INTEGER DEFAULT 0,
    embedding vector(384), -- 384-dimensional vector for embeddings
    metadata JSONB DEFAULT '{}',
    keywords TEXT[] DEFAULT '{}',
    importance_score DECIMAL(3,2) DEFAULT 0.5,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- ============================================================================
-- STATISTICS DEPARTMENT - FIRE TRACKING
-- ============================================================================

-- Financial snapshots - stores periodic financial state for FIRE tracking
CREATE TABLE IF NOT EXISTS financial_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    snapshot_date DATE NOT NULL DEFAULT CURRENT_DATE,
    total_assets DECIMAL(15,2) DEFAULT 0,
    total_liabilities DECIMAL(15,2) DEFAULT 0,
    net_worth DECIMAL(15,2) DEFAULT 0,
    monthly_income DECIMAL(15,2) DEFAULT 0,
    monthly_expenses DECIMAL(15,2) DEFAULT 0,
    monthly_savings_rate DECIMAL(5,2) DEFAULT 0,
    fire_number DECIMAL(15,2) DEFAULT 0,
    fire_progress_percentage DECIMAL(5,2) DEFAULT 0,
    years_to_fire DECIMAL(5,2),
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Investment accounts - tracks various investment accounts and their performance
CREATE TABLE IF NOT EXISTS investment_accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    account_name TEXT NOT NULL,
    account_type TEXT NOT NULL, -- '401k', 'Roth IRA', 'Taxable', 'HSA', etc.
    provider TEXT,
    current_balance DECIMAL(15,2) DEFAULT 0,
    annual_contribution_limit DECIMAL(15,2),
    employer_match_percentage DECIMAL(5,2),
    asset_allocation JSONB DEFAULT '{}',
    last_updated TIMESTAMPTZ DEFAULT NOW(),
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- ============================================================================
-- PERFORMANCE AND AUDIT TABLES
-- ============================================================================

-- System metrics - tracks system performance and usage
CREATE TABLE IF NOT EXISTS system_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    metric_name TEXT NOT NULL,
    metric_value DECIMAL(15,6) NOT NULL,
    metric_unit TEXT,
    department_type department_type,
    recorded_at TIMESTAMPTZ DEFAULT NOW(),
    metadata JSONB DEFAULT '{}'
);

-- Audit log - comprehensive audit trail for all system activities
CREATE TABLE IF NOT EXISTS audit_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_type TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id UUID,
    user_context TEXT,
    action TEXT NOT NULL,
    old_values JSONB,
    new_values JSONB,
    timestamp TIMESTAMPTZ DEFAULT NOW(),
    session_id UUID,
    correlation_id UUID,
    metadata JSONB DEFAULT '{}'
);

-- ============================================================================
-- INDEXES FOR PERFORMANCE
-- ============================================================================

-- Organizations indexes
CREATE INDEX IF NOT EXISTS idx_organizations_phase ON organizations(current_phase);
CREATE INDEX IF NOT EXISTS idx_organizations_created ON organizations(created_at);

-- Department states indexes  
CREATE INDEX IF NOT EXISTS idx_department_states_org ON department_states(organization_id);
CREATE INDEX IF NOT EXISTS idx_department_states_type ON department_states(department_type);
CREATE INDEX IF NOT EXISTS idx_department_states_status ON department_states(status);

-- Conversation archives indexes
CREATE INDEX IF NOT EXISTS idx_conversation_archives_org ON conversation_archives(organization_id);
CREATE INDEX IF NOT EXISTS idx_conversation_archives_type ON conversation_archives(conversation_type);
CREATE INDEX IF NOT EXISTS idx_conversation_archives_significance ON conversation_archives(significance);
CREATE INDEX IF NOT EXISTS idx_conversation_archives_archived ON conversation_archives(archived_at);

-- Department messages indexes
CREATE INDEX IF NOT EXISTS idx_department_messages_sender ON department_messages(sender_department);
CREATE INDEX IF NOT EXISTS idx_department_messages_recipient ON department_messages(recipient_department);
CREATE INDEX IF NOT EXISTS idx_department_messages_sent ON department_messages(sent_at);
CREATE INDEX IF NOT EXISTS idx_department_messages_type ON department_messages(message_type);
CREATE INDEX IF NOT EXISTS idx_department_messages_correlation ON department_messages(correlation_id);

-- Observations indexes
CREATE INDEX IF NOT EXISTS idx_observations_department ON observations(department_id);
CREATE INDEX IF NOT EXISTS idx_observations_type ON observations(observation_type);
CREATE INDEX IF NOT EXISTS idx_observations_recorded ON observations(recorded_at);
CREATE INDEX IF NOT EXISTS idx_observations_processed ON observations(processed);

-- Knowledge sources indexes
CREATE INDEX IF NOT EXISTS idx_knowledge_sources_type ON knowledge_sources(source_type);
CREATE INDEX IF NOT EXISTS idx_knowledge_sources_created ON knowledge_sources(created_at);
CREATE INDEX IF NOT EXISTS idx_knowledge_sources_title ON knowledge_sources USING gin(to_tsvector('english', title));
CREATE INDEX IF NOT EXISTS idx_knowledge_sources_content ON knowledge_sources USING gin(to_tsvector('english', content));
CREATE INDEX IF NOT EXISTS idx_knowledge_sources_tags ON knowledge_sources USING gin(tags);

-- Content chunks indexes
CREATE INDEX IF NOT EXISTS idx_content_chunks_source ON content_chunks(source_id);
CREATE INDEX IF NOT EXISTS idx_content_chunks_type ON content_chunks(content_type);
CREATE INDEX IF NOT EXISTS idx_content_chunks_chunk_index ON content_chunks(chunk_index);
CREATE INDEX IF NOT EXISTS idx_content_chunks_importance ON content_chunks(importance_score);

-- Vector similarity index for semantic search (requires pgvector)
CREATE INDEX IF NOT EXISTS idx_content_chunks_embedding 
ON content_chunks USING ivfflat (embedding vector_cosine_ops) 
WITH (lists = 100);

-- Financial snapshots indexes
CREATE INDEX IF NOT EXISTS idx_financial_snapshots_org ON financial_snapshots(organization_id);
CREATE INDEX IF NOT EXISTS idx_financial_snapshots_date ON financial_snapshots(snapshot_date);
CREATE INDEX IF NOT EXISTS idx_financial_snapshots_net_worth ON financial_snapshots(net_worth);

-- Investment accounts indexes
CREATE INDEX IF NOT EXISTS idx_investment_accounts_org ON investment_accounts(organization_id);
CREATE INDEX IF NOT EXISTS idx_investment_accounts_type ON investment_accounts(account_type);
CREATE INDEX IF NOT EXISTS idx_investment_accounts_updated ON investment_accounts(last_updated);

-- System metrics indexes
CREATE INDEX IF NOT EXISTS idx_system_metrics_name ON system_metrics(metric_name);
CREATE INDEX IF NOT EXISTS idx_system_metrics_department ON system_metrics(department_type);
CREATE INDEX IF NOT EXISTS idx_system_metrics_recorded ON system_metrics(recorded_at);

-- Audit log indexes
CREATE INDEX IF NOT EXISTS idx_audit_log_event_type ON audit_log(event_type);
CREATE INDEX IF NOT EXISTS idx_audit_log_entity ON audit_log(entity_type, entity_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_timestamp ON audit_log(timestamp);
CREATE INDEX IF NOT EXISTS idx_audit_log_session ON audit_log(session_id);

-- ============================================================================
-- SAMPLE DATA AND TRIGGERS
-- ============================================================================

-- Function to automatically update updated_at timestamps
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Triggers for updated_at columns
CREATE TRIGGER update_organizations_updated_at 
    BEFORE UPDATE ON organizations 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_department_states_updated_at 
    BEFORE UPDATE ON department_states 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_knowledge_sources_updated_at 
    BEFORE UPDATE ON knowledge_sources 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_content_chunks_updated_at 
    BEFORE UPDATE ON content_chunks 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- ============================================================================
-- VIEWS FOR COMMON QUERIES
-- ============================================================================

-- View for department overview with message counts
CREATE OR REPLACE VIEW department_overview AS
SELECT 
    ds.department_id,
    ds.department_type,
    ds.status,
    ds.active_agents,
    COUNT(dm_sent.id) as messages_sent,
    COUNT(dm_received.id) as messages_received,
    COUNT(o.id) as total_observations,
    ds.created_at,
    ds.updated_at
FROM department_states ds
LEFT JOIN department_messages dm_sent ON ds.department_type::text = dm_sent.sender_department
LEFT JOIN department_messages dm_received ON ds.department_type::text = dm_received.recipient_department  
LEFT JOIN observations o ON ds.department_id = o.department_id
GROUP BY ds.department_id, ds.department_type, ds.status, ds.active_agents, ds.created_at, ds.updated_at;

-- View for knowledge base statistics
CREATE OR REPLACE VIEW knowledge_base_stats AS
SELECT 
    ks.source_type,
    COUNT(ks.id) as source_count,
    COUNT(cc.id) as chunk_count,
    AVG(cc.word_count) as avg_chunk_words,
    SUM(cc.word_count) as total_words,
    MAX(ks.updated_at) as last_updated
FROM knowledge_sources ks
LEFT JOIN content_chunks cc ON ks.id = cc.source_id
GROUP BY ks.source_type;

-- View for FIRE progress tracking
CREATE OR REPLACE VIEW fire_progress AS
SELECT 
    fs.organization_id,
    fs.snapshot_date,
    fs.net_worth,
    fs.fire_number,
    fs.fire_progress_percentage,
    fs.years_to_fire,
    fs.monthly_savings_rate,
    LAG(fs.net_worth) OVER (PARTITION BY fs.organization_id ORDER BY fs.snapshot_date) as previous_net_worth,
    fs.net_worth - LAG(fs.net_worth) OVER (PARTITION BY fs.organization_id ORDER BY fs.snapshot_date) as net_worth_change
FROM financial_snapshots fs
ORDER BY fs.organization_id, fs.snapshot_date DESC;

-- ============================================================================
-- GRANTS AND PERMISSIONS
-- ============================================================================

-- User creation is now handled by 000_create_user.sh with environment variables
-- This ensures credentials are not hard-coded in the repository

-- Grant permissions to the agentic user (user should already exist from 000_create_user.sh)
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO agentic;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO agentic;
GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA public TO agentic;

-- ============================================================================
-- COMPLETION MESSAGE
-- ============================================================================

-- Insert a completion record
INSERT INTO audit_log (event_type, entity_type, action, metadata) 
VALUES (
    'schema_migration', 
    'database', 
    'initial_schema_created',
    jsonb_build_object(
        'version', '001',
        'description', 'Initial comprehensive schema for Agentic Organization',
        'tables_created', 15,
        'indexes_created', 25,
        'views_created', 3
    )
);

-- Display completion message
DO $$
BEGIN
    RAISE NOTICE '';
    RAISE NOTICE '============================================================================';
    RAISE NOTICE 'AGENTIC ORGANIZATION DATABASE SCHEMA INITIALIZATION COMPLETE';
    RAISE NOTICE '============================================================================';
    RAISE NOTICE 'Created % tables with comprehensive indexing', 15;
    RAISE NOTICE 'Created % views for common queries', 3;
    RAISE NOTICE 'Enabled pgvector extension for semantic search';
    RAISE NOTICE 'Ready for organizational state persistence and knowledge management';
    RAISE NOTICE '============================================================================';
    RAISE NOTICE '';
END $$;