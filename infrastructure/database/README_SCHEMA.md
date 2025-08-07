# 📊 Agentic Organization Database Schema Reference

## 🔗 DBeaver Connection Details

```
Host: localhost
Port: 5432
Database: agentic
Username: agentic## 📁 Database Migration Files

| File | Purpose | Description |
|------|---------|-------------|
| `000_create_user.sh` | User Setup | Creates database user with environment variables |
| `001_initial_schema.sql` | Core Schema | Complete initial database schema with all tables |
| `002_pgvector_enhanced.sql` | Enhanced Features | Consolidated: search, analytics, conditional pgvector support |

### Migration Order
1. Run `000_create_user.sh` to create database user
2. Run `001_initial_schema.sql` to create core tables and schema
3. Run `002_pgvector_enhanced.sql` for enhanced features and pgvector supportgentic_password
```

## 📋 Database Tables Overview

### 🏢 Organizational Core
| Table | Purpose | Key Columns |
|-------|---------|-------------|
| `organizations` | Main organizational entity | id, mission_statement, current_phase, financial_profile |
| `department_states` | Individual department configurations | department_id, department_type, working_memory, learning_data |
| `conversation_archives` | Significant conversations | title, content, conversation_type, significance |

### 💬 Communication & Learning
| Table | Purpose | Key Columns |
|-------|---------|-------------|
| `department_messages` | Inter-department communications | sender_department, recipient_department, message_type, content |
| `observations` | Learning data and patterns | department_id, observation_type, data, confidence_score |
| `audit_log` | Complete system audit trail | event_type, entity_type, action, metadata |

### 📚 Knowledge Management (Library Department)
| Table | Purpose | Key Columns |
|-------|---------|-------------|
| `knowledge_sources` | Books, articles, web content | title, source_type, content, summary, author |
| `content_chunks` | Processed content pieces | source_id, content, content_type, word_count |

### 💰 Financial Tracking (Statistics Department)
| Table | Purpose | Key Columns |
|-------|---------|-------------|
| `financial_snapshots` | Periodic financial state | net_worth, fire_number, fire_progress_percentage |
| `investment_accounts` | Investment account tracking | account_name, account_type, current_balance |

### 📈 Performance & Monitoring
| Table | Purpose | Key Columns |
|-------|---------|-------------|
| `system_metrics` | System performance data | metric_name, metric_value, department_type |

## 🔍 Useful Queries for Exploration

### Organizational Overview
```sql
SELECT 
    o.current_phase,
    o.creation_timestamp,
    (o.financial_profile->>'fire_target')::numeric as fire_target,
    (o.financial_profile->>'current_net_worth')::numeric as net_worth
FROM organizations o;
```

### Department Status
```sql
SELECT 
    department_type,
    status,
    active_agents,
    created_at
FROM department_states
ORDER BY department_type;
```

### Knowledge Base Summary
```sql
SELECT 
    source_type,
    COUNT(*) as source_count,
    COUNT(cc.id) as chunk_count
FROM knowledge_sources ks
LEFT JOIN content_chunks cc ON ks.id = cc.source_id
GROUP BY source_type;
```

### FIRE Progress
```sql
SELECT 
    snapshot_date,
    net_worth,
    fire_number,
    fire_progress_percentage,
    years_to_fire
FROM financial_snapshots
ORDER BY snapshot_date DESC;
```

### Recent Department Messages
```sql
SELECT 
    sender_department,
    recipient_department,
    message_type,
    sent_at,
    content->>'summary' as summary
FROM department_messages
ORDER BY sent_at DESC
LIMIT 10;
```

### Learning Activity
```sql
SELECT 
    ds.department_type,
    COUNT(o.id) as observation_count,
    AVG(o.confidence_score) as avg_confidence
FROM department_states ds
LEFT JOIN observations o ON ds.department_id = o.department_id
WHERE o.recorded_at >= NOW() - INTERVAL '30 days'
GROUP BY ds.department_type;
```

## 🛠️ Utility Functions Available

### FIRE Metrics Calculation
```sql
SELECT * FROM calculate_fire_metrics('org_id_here');
```

### Department Message Statistics
```sql
SELECT * FROM get_department_message_stats('Library', 30);
```

### Learning Insights
```sql
SELECT * FROM get_learning_insights('dept_id_here', 30);
```

## 📊 Views for Quick Analysis

### Department Overview
```sql
SELECT * FROM department_overview;
```

### Knowledge Base Stats
```sql
SELECT * FROM knowledge_base_stats;
```

### FIRE Progress Tracking
```sql
SELECT * FROM fire_progress;
```

## 🔧 Maintenance Operations

### Refresh Analytics Views
```sql
SELECT refresh_analytics_views();
```

### Cleanup Old Audit Logs
```sql
SELECT cleanup_old_audit_logs(90); -- Keep 90 days
```

## � Database Migration Files

| File | Purpose | Description |
|------|---------|-------------|
| `000_create_user.sh` | User Setup | Creates database user with environment variables |
| `001_initial_schema.sql` | Core Schema | Complete initial database schema with all tables |
| `003_pgvector_enhanced.sql` | Enhanced Features | Consolidated: search, analytics, conditional pgvector support |

### Migration Order
1. Run `000_create_user.sh` to create database user
2. Run `001_initial_schema.sql` to create core tables and schema
3. Run `003_pgvector_enhanced.sql` for enhanced features and pgvector support

All migrations include comprehensive error handling and conditional feature enablement.

## 📝 Sample Data Available

The database includes sample data for immediate testing:
- 1 organization with mission statement and financial profile (obfuscated values)
- 4 active departments (Library, Statistics, Research, Archive)
- Sample knowledge sources including investment strategy documentation
- 1 financial snapshot showing FIRE progress with generic values

## � Vector Search Capabilities

The database includes intelligent pgvector support:
- **pgvector Available**: Full semantic search with vector embeddings
- **pgvector Unavailable**: Graceful fallback to text-based search
- **Automatic Detection**: System automatically detects and adapts

### Enhanced Search Functions
- `semantic_search_enhanced()` - Intelligent search with vector/text fallback
- `generate_sample_embeddings()` - Creates sample embeddings for testing
- `analyze_system_performance()` - Reports on vector search capabilities

## 🔐 Security Notes

- All tables use UUID primary keys
- JSONB columns for flexible metadata storage
- Audit trail for all significant operations
- Row-level security policies ready for multi-tenant setup
- Proper foreign key constraints for data integrity

The database is now fully functional and ready for use with DBeaver and the Agentic Organization system!
