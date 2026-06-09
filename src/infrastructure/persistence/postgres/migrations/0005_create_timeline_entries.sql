CREATE TABLE telemetry_session_timeline_entries (

    id UUID PRIMARY KEY,

    session_id UUID NOT NULL,

    entry_type VARCHAR(100) NOT NULL,

    occurred_at TIMESTAMPTZ NOT NULL,

    actor VARCHAR(255) NULL,

    metadata_json JSONB NULL,

    CONSTRAINT fk_timeline_session
    FOREIGN KEY(session_id)
    REFERENCES telemetry_sessions(id)
    ON DELETE CASCADE
);