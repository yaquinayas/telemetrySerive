-- public.activity_definitions definition

-- Drop table

-- DROP TABLE public.activity_definitions;
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- tipos de datos
-- DROP TYPE public._activity_session_state;

CREATE TYPE public."activity_session_state" AS ENUM (
	'Started',
	'Paused',
	'Completed',
	'Cancelled');

-- DROP TYPE public."session_source";

CREATE TYPE public."session_source" AS ENUM (
	'Manual',
	'Mobile',
	'Desktop',
	'Wearable',
	'Api');

-- DROP TYPE public."telemetry_session_status";

CREATE TYPE public."telemetry_session_status" AS ENUM (
	'ACTIVE',
	'COMPLETED',
	'CRASHED');

-- DROP TYPE public."telemetry_source";

CREATE TYPE public."telemetry_source" AS ENUM (
	'BROWSER',
	'DESKTOP',
	'MOBILE',
	'WEARABLE',
	'API');


--inicio bd --


CREATE TABLE public.activity_definitions (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	"name" varchar(255) NOT NULL,
	description text NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_definitions_code_key UNIQUE (code),
	CONSTRAINT activity_definitions_pkey PRIMARY KEY (id)
);


-- public.outbox_events definition

-- Drop table

-- DROP TABLE public.outbox_events;

CREATE TABLE public.outbox_events (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	aggregate_id uuid NOT NULL,
	aggregate_type varchar(150) NOT NULL,
	event_type varchar(150) NOT NULL,
	payload jsonb NOT NULL,
	occurred_at timestamptz NOT NULL,
	processed bool DEFAULT false NOT NULL,
	processed_at timestamptz NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT outbox_events_pkey PRIMARY KEY (id)
);
CREATE INDEX idx_outbox_aggregate ON public.outbox_events USING btree (aggregate_id);
CREATE INDEX idx_outbox_aggregate_id ON public.outbox_events USING btree (aggregate_id);
CREATE INDEX idx_outbox_processed ON public.outbox_events USING btree (processed);


-- public.telemetry_classification_rules definition

-- Drop table

-- DROP TABLE public.telemetry_classification_rules;

CREATE TABLE public.telemetry_classification_rules (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	rule_name varchar(255) NOT NULL,
	application_name varchar(255) NULL,
	"domain" varchar(255) NULL,
	category varchar(100) NOT NULL,
	priority int4 DEFAULT 0 NOT NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT telemetry_classification_rules_pkey PRIMARY KEY (id)
);


-- public.telemetry_definitions definition

-- Drop table

-- DROP TABLE public.telemetry_definitions;

CREATE TABLE public.telemetry_definitions (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	code varchar(100) NOT NULL,
	"name" varchar(255) NOT NULL,
	description text NULL,
	active bool DEFAULT true NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT telemetry_definitions_code_key UNIQUE (code),
	CONSTRAINT telemetry_definitions_pkey PRIMARY KEY (id)
);


-- public.activity_sessions definition

-- Drop table

-- DROP TABLE public.activity_sessions;

CREATE TABLE public.activity_sessions (
	id uuid NOT NULL,
	teacher_id uuid NOT NULL,
	activity_definition_id uuid NOT NULL,
	state text NOT NULL,
	"source" text NOT NULL,
	started_at timestamptz NOT NULL,
	ended_at timestamptz NULL,
	total_duration_seconds int8 DEFAULT 0 NOT NULL,
	context_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	"version" int8 DEFAULT 1 NOT NULL,
	created_at timestamptz NOT NULL,
	updated_at timestamptz NOT NULL,
	CONSTRAINT activity_sessions_pkey PRIMARY KEY (id),
	CONSTRAINT fk_activity_session_definition FOREIGN KEY (activity_definition_id) REFERENCES public.activity_definitions(id)
);
CREATE INDEX idx_activity_sessions_activity_definition_id ON public.activity_sessions USING btree (activity_definition_id);
CREATE INDEX idx_activity_sessions_started_at ON public.activity_sessions USING btree (started_at);
CREATE INDEX idx_activity_sessions_state ON public.activity_sessions USING btree (state);
CREATE INDEX idx_activity_sessions_teacher_id ON public.activity_sessions USING btree (teacher_id);
CREATE INDEX idx_activity_sessions_updated_at ON public.activity_sessions USING btree (updated_at);
CREATE UNIQUE INDEX uq_activity_session_id_version ON public.activity_sessions USING btree (id, version);


-- public.telemetry_sessions definition

-- Drop table

-- DROP TABLE public.telemetry_sessions;

CREATE TABLE public.telemetry_sessions (
	id uuid NOT NULL,
	teacher_id uuid NOT NULL,
	telemetry_definition_id uuid NOT NULL,
	"source" public."telemetry_source" NOT NULL,
	status public."telemetry_session_status" NOT NULL,
	device_id varchar(255) NULL,
	context_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	started_at timestamptz NOT NULL,
	ended_at timestamptz NULL,
	total_duration_seconds int8 DEFAULT 0 NOT NULL,
	"version" int8 DEFAULT 1 NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	updated_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT telemetry_sessions_pkey PRIMARY KEY (id),
	CONSTRAINT fk_telemetry_session_definition FOREIGN KEY (telemetry_definition_id) REFERENCES public.telemetry_definitions(id)
);
CREATE INDEX idx_telemetry_sessions_definition ON public.telemetry_sessions USING btree (telemetry_definition_id);
CREATE INDEX idx_telemetry_sessions_started_at ON public.telemetry_sessions USING btree (started_at);
CREATE INDEX idx_telemetry_sessions_status ON public.telemetry_sessions USING btree (status);
CREATE INDEX idx_telemetry_sessions_teacher ON public.telemetry_sessions USING btree (teacher_id);
CREATE INDEX idx_telemetry_sessions_updated_at ON public.telemetry_sessions USING btree (updated_at);
CREATE UNIQUE INDEX uq_telemetry_session_version ON public.telemetry_sessions USING btree (id, version);


-- public.telemetry_timeline_entries definition

-- Drop table

-- DROP TABLE public.telemetry_timeline_entries;

CREATE TABLE public.telemetry_timeline_entries (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	telemetry_session_id uuid NOT NULL,
	occurred_at timestamptz NOT NULL,
	event_type varchar(100) NOT NULL,
	application_name varchar(255) NOT NULL,
	url text NULL,
	"domain" varchar(255) NULL,
	metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT telemetry_timeline_entries_pkey PRIMARY KEY (id),
	CONSTRAINT fk_telemetry_timeline_session FOREIGN KEY (telemetry_session_id) REFERENCES public.telemetry_sessions(id) ON DELETE CASCADE
);
CREATE INDEX idx_telemetry_timeline_application ON public.telemetry_timeline_entries USING btree (application_name);
CREATE INDEX idx_telemetry_timeline_domain ON public.telemetry_timeline_entries USING btree (domain);
CREATE INDEX idx_telemetry_timeline_event_type ON public.telemetry_timeline_entries USING btree (event_type);
CREATE INDEX idx_telemetry_timeline_occurred_at ON public.telemetry_timeline_entries USING btree (occurred_at);
CREATE INDEX idx_telemetry_timeline_session ON public.telemetry_timeline_entries USING btree (telemetry_session_id);


-- public.activity_session_evidences definition

-- Drop table

-- DROP TABLE public.activity_session_evidences;

CREATE TABLE public.activity_session_evidences (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	activity_session_id uuid NOT NULL,
	evidence_type varchar(100) NOT NULL,
	file_url text NULL,
	notes text NULL,
	metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_session_evidences_pkey PRIMARY KEY (id),
	CONSTRAINT fk_evidence_activity_session FOREIGN KEY (activity_session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE
);
CREATE INDEX idx_evidences_activity_session_id ON public.activity_session_evidences USING btree (activity_session_id);


-- public.activity_session_linked_responses definition

-- Drop table

-- DROP TABLE public.activity_session_linked_responses;

CREATE TABLE public.activity_session_linked_responses (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	activity_session_id uuid NOT NULL,
	external_response_id uuid NOT NULL,
	response_source varchar(100) NOT NULL,
	linked_at timestamptz DEFAULT now() NOT NULL,
	metadata_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	CONSTRAINT activity_session_linked_responses_pkey PRIMARY KEY (id),
	CONSTRAINT fk_linked_response_activity_session FOREIGN KEY (activity_session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE
);
CREATE INDEX idx_linked_responses_activity_session_id ON public.activity_session_linked_responses USING btree (activity_session_id);


-- public.activity_session_timeline_entries definition

-- Drop table

-- DROP TABLE public.activity_session_timeline_entries;

CREATE TABLE public.activity_session_timeline_entries (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	activity_session_id uuid NOT NULL,
	event_type varchar(100) NOT NULL,
	occurred_at timestamptz NOT NULL,
	payload_json jsonb DEFAULT '{}'::jsonb NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT activity_session_timeline_entries_pkey PRIMARY KEY (id),
	CONSTRAINT fk_timeline_activity_session FOREIGN KEY (activity_session_id) REFERENCES public.activity_sessions(id) ON DELETE CASCADE
);
CREATE INDEX idx_timeline_activity_session_id ON public.activity_session_timeline_entries USING btree (activity_session_id);


-- public.telemetry_classifications definition

-- Drop table

-- DROP TABLE public.telemetry_classifications;

CREATE TABLE public.telemetry_classifications (
	id uuid DEFAULT uuid_generate_v4() NOT NULL,
	telemetry_timeline_entry_id uuid NOT NULL,
	category varchar(100) NOT NULL,
	confidence numeric(5, 2) NOT NULL,
	classified_by varchar(50) NOT NULL,
	created_at timestamptz DEFAULT now() NOT NULL,
	CONSTRAINT telemetry_classifications_pkey PRIMARY KEY (id),
	CONSTRAINT fk_telemetry_classification_entry FOREIGN KEY (telemetry_timeline_entry_id) REFERENCES public.telemetry_timeline_entries(id) ON DELETE CASCADE
);
CREATE INDEX idx_classification_category ON public.telemetry_classifications USING btree (category);