CREATE TABLE telemetry_sessions (

    id UUID PRIMARY KEY,

    teacher_id UUID NOT NULL,

    telemetry_definition_id UUID NOT NULL,

    state VARCHAR(50) NOT NULL,

    source VARCHAR(50) NOT NULL,

    started_at TIMESTAMPTZ NOT NULL,

    ended_at TIMESTAMPTZ NULL,

    total_duration_seconds BIGINT NOT NULL,

    context_json JSONB NOT NULL,

    metadata_json JSONB NOT NULL,

    version BIGINT NOT NULL,

    created_at TIMESTAMPTZ NOT NULL,

    updated_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_telemetry_sessions_teacher
ON telemetry_sessions(teacher_id);

CREATE INDEX idx_telemetry_sessions_state
ON telemetry_sessions(state);