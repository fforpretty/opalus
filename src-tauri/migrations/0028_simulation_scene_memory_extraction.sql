-- Phase 2.2.2: extraction run ledger + Hybrid candidate queue.
-- Message sources stay soft-linked (no FK to simulation_messages).

CREATE TABLE simulation_scene_memory_extractions (
    id TEXT NOT NULL PRIMARY KEY,
    session_id TEXT NOT NULL,
    source_assistant_message_id TEXT NOT NULL,
    source_response_group_id TEXT NOT NULL,
    status TEXT NOT NULL
        CHECK (status IN ('pending', 'running', 'completed', 'failed')),
    effective_mode TEXT NOT NULL
        CHECK (effective_mode IN ('auto', 'hybrid')),
    error_code TEXT,
    created_count INTEGER NOT NULL DEFAULT 0
        CHECK (created_count >= 0),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES simulation_sessions(id) ON DELETE CASCADE,
    UNIQUE (session_id, source_assistant_message_id)
);

CREATE INDEX idx_scene_memory_extractions_session
    ON simulation_scene_memory_extractions(session_id, updated_at DESC);

CREATE TABLE simulation_scene_memory_candidates (
    id TEXT NOT NULL PRIMARY KEY,
    session_id TEXT NOT NULL,
    extraction_id TEXT,
    kind TEXT NOT NULL
        CHECK (kind IN ('event', 'fact', 'object', 'decision')),
    draft_content TEXT NOT NULL
        CHECK (length(trim(draft_content)) > 0),
    subject TEXT,
    source_assistant_message_id TEXT NOT NULL,
    source_response_group_id TEXT NOT NULL,
    source_user_message_id TEXT,
    status TEXT NOT NULL
        CHECK (status IN ('pending', 'confirmed', 'dismissed')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES simulation_sessions(id) ON DELETE CASCADE,
    FOREIGN KEY (extraction_id) REFERENCES simulation_scene_memory_extractions(id) ON DELETE SET NULL
);

CREATE INDEX idx_scene_memory_candidates_session_status
    ON simulation_scene_memory_candidates(session_id, status);

CREATE INDEX idx_scene_memory_candidates_source
    ON simulation_scene_memory_candidates(source_assistant_message_id);
