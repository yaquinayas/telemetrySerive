CREATE TABLE telemetry_event_batches (
    batch_id UUID PRIMARY KEY,
    telemetry_session_id UUID NOT NULL,
    payload_hash VARCHAR(64) NOT NULL,
    processed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_telemetry_event_batch_session
        FOREIGN KEY (telemetry_session_id)
        REFERENCES telemetry_sessions(id)
        ON DELETE CASCADE
);

CREATE INDEX idx_telemetry_event_batches_session
ON telemetry_event_batches(telemetry_session_id);
