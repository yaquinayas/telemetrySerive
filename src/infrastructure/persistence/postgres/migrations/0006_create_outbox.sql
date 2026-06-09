CREATE TABLE outbox_events (

    id UUID PRIMARY KEY,

    aggregate_id UUID NOT NULL,

    event_type VARCHAR(255) NOT NULL,

    payload JSONB NOT NULL,

    occurred_at TIMESTAMPTZ NOT NULL,

    processed_at TIMESTAMPTZ NULL
);