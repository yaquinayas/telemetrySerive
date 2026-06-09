CREATE TABLE telemetry_session_duration_windows (

    id BIGSERIAL PRIMARY KEY,

    session_id UUID NOT NULL,

    started_at TIMESTAMPTZ NOT NULL,

    ended_at TIMESTAMPTZ NULL,

    CONSTRAINT fk_duration_window_session
    FOREIGN KEY(session_id)
    REFERENCES telemetry_sessions(id)
    ON DELETE CASCADE
);