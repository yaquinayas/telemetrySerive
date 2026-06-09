-- =========================================================
-- EXTENSIONS
-- =========================================================

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- =========================================================
-- ENUMS
-- =========================================================

CREATE TYPE telemetry_session_status AS ENUM (
    'ACTIVE',
    'COMPLETED',
    'CRASHED'
);

CREATE TYPE telemetry_source AS ENUM (
    'BROWSER',
    'DESKTOP',
    'MOBILE',
    'WEARABLE',
    'API'
);

-- =========================================================
-- TEACHERS
-- =========================================================

CREATE TABLE teachers (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    full_name VARCHAR(255) NOT NULL,

    email VARCHAR(255) UNIQUE NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- =========================================================
-- TELEMETRY DEFINITIONS
-- =========================================================

CREATE TABLE telemetry_definitions (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    code VARCHAR(100) NOT NULL UNIQUE,

    name VARCHAR(255) NOT NULL,

    description TEXT,

    active BOOLEAN NOT NULL DEFAULT TRUE,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- =========================================================
-- TELEMETRY SESSIONS
-- =========================================================

CREATE TABLE telemetry_sessions (

    id UUID PRIMARY KEY,

    teacher_id UUID NOT NULL,

    telemetry_definition_id UUID NOT NULL,

    source telemetry_source NOT NULL,

    status telemetry_session_status NOT NULL,

    device_id VARCHAR(255),

    context_json JSONB NOT NULL DEFAULT '{}'::jsonb,

    started_at TIMESTAMPTZ NOT NULL,

    ended_at TIMESTAMPTZ,

    total_duration_seconds BIGINT NOT NULL DEFAULT 0,

    version BIGINT NOT NULL DEFAULT 1,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_telemetry_session_teacher
        FOREIGN KEY (teacher_id)
        REFERENCES teachers(id),

    CONSTRAINT fk_telemetry_session_definition
        FOREIGN KEY (telemetry_definition_id)
        REFERENCES telemetry_definitions(id)
);

-- =========================================================
-- TELEMETRY EVENTS
-- =========================================================

CREATE TABLE telemetry_timeline_entries (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    telemetry_session_id UUID NOT NULL,

    occurred_at TIMESTAMPTZ NOT NULL,

    event_type VARCHAR(100) NOT NULL,

    application_name VARCHAR(255) NOT NULL,

    url TEXT,

    domain VARCHAR(255),

    metadata_json JSONB NOT NULL DEFAULT '{}'::jsonb,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_telemetry_timeline_session
        FOREIGN KEY (telemetry_session_id)
        REFERENCES telemetry_sessions(id)
        ON DELETE CASCADE
);

-- =========================================================
-- CLASSIFICATION RULES
-- =========================================================

CREATE TABLE telemetry_classification_rules (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    rule_name VARCHAR(255) NOT NULL,

    application_name VARCHAR(255),

    domain VARCHAR(255),

    category VARCHAR(100) NOT NULL,

    priority INTEGER NOT NULL DEFAULT 0,

    active BOOLEAN NOT NULL DEFAULT TRUE,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- =========================================================
-- AUTOMATIC / MANUAL CLASSIFICATIONS
-- =========================================================

CREATE TABLE telemetry_classifications (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    telemetry_timeline_entry_id UUID NOT NULL,

    category VARCHAR(100) NOT NULL,

    confidence NUMERIC(5,2) NOT NULL,

    classified_by VARCHAR(50) NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_telemetry_classification_entry
        FOREIGN KEY (telemetry_timeline_entry_id)
        REFERENCES telemetry_timeline_entries(id)
        ON DELETE CASCADE
);

-- =========================================================
-- OUTBOX EVENTS
-- =========================================================

CREATE TABLE outbox_events (

    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),

    aggregate_id UUID NOT NULL,

    aggregate_type VARCHAR(150) NOT NULL,

    event_type VARCHAR(150) NOT NULL,

    payload JSONB NOT NULL,

    occurred_at TIMESTAMPTZ NOT NULL,

    processed BOOLEAN NOT NULL DEFAULT FALSE,

    processed_at TIMESTAMPTZ,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- =========================================================
-- INDEXES
-- =========================================================

CREATE INDEX idx_telemetry_sessions_teacher
ON telemetry_sessions(teacher_id);

CREATE INDEX idx_telemetry_sessions_definition
ON telemetry_sessions(telemetry_definition_id);

CREATE INDEX idx_telemetry_sessions_status
ON telemetry_sessions(status);

CREATE INDEX idx_telemetry_sessions_started_at
ON telemetry_sessions(started_at);

CREATE INDEX idx_telemetry_sessions_updated_at
ON telemetry_sessions(updated_at);

CREATE INDEX idx_telemetry_timeline_session
ON telemetry_timeline_entries(telemetry_session_id);

CREATE INDEX idx_telemetry_timeline_occurred_at
ON telemetry_timeline_entries(occurred_at);

CREATE INDEX idx_telemetry_timeline_event_type
ON telemetry_timeline_entries(event_type);

CREATE INDEX idx_telemetry_timeline_application
ON telemetry_timeline_entries(application_name);

CREATE INDEX idx_telemetry_timeline_domain
ON telemetry_timeline_entries(domain);

CREATE INDEX idx_classification_category
ON telemetry_classifications(category);

CREATE INDEX idx_outbox_processed
ON outbox_events(processed);

CREATE INDEX idx_outbox_aggregate
ON outbox_events(aggregate_id);

CREATE UNIQUE INDEX uq_telemetry_session_version
ON telemetry_sessions(id, version);

-- =========================================================
-- VIEW FOR TIME SEGMENTS
-- =========================================================

CREATE VIEW telemetry_usage_segments AS
SELECT
    t.id,
    ts.teacher_id,
    t.application_name,
    t.domain,
    t.url,
    t.occurred_at AS started_at,

    LEAD(t.occurred_at)
        OVER (
            PARTITION BY ts.teacher_id
            ORDER BY t.occurred_at
        ) AS ended_at

FROM telemetry_timeline_entries t
INNER JOIN telemetry_sessions ts
    ON ts.id = t.telemetry_session_id;
-- =========================================================
/*Navegador json
{
  "event_type": "PAGE_CHANGED",
  "application_name": "Chrome",
  "url": "https://moodle.universidad.edu/course/123",
  "domain": "moodle.universidad.edu",
  "metadata_json": {}
} 

Teams
{
  "event_type": "APPLICATION_ACTIVE",
  "application_name": "Microsoft Teams",
  "metadata_json": {}
}
VsCode
{
  "event_type": "APPLICATION_ACTIVE",
  "application_name": "Visual Studio Code",
  "metadata_json": {}
}

*/