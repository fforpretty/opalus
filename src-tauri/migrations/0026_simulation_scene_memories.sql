-- Phase 2.2.1: Scene Memory V1 confirmed memories.
-- Bound to a specific assistant message version; timeline activity is evaluated
-- dynamically via join (is_active_version), not a persisted flag.
-- Soft-delete via user_deleted so later auto-extract can respect tombstones.
-- No FK to simulation_messages (avoid cascading historical source rows).

CREATE TABLE simulation_scene_memories (
    id TEXT NOT NULL PRIMARY KEY,
    session_id TEXT NOT NULL,
    kind TEXT NOT NULL
        CHECK (kind IN ('event', 'fact', 'object', 'decision')),
    content TEXT NOT NULL
        CHECK (length(trim(content)) > 0),
    subject TEXT,
    source_assistant_message_id TEXT NOT NULL,
    source_response_group_id TEXT NOT NULL,
    source_user_message_id TEXT,
    origin TEXT NOT NULL
        CHECK (origin IN ('user_created', 'user_edited')),
    user_deleted INTEGER NOT NULL DEFAULT 0
        CHECK (user_deleted IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES simulation_sessions(id) ON DELETE CASCADE
);

CREATE INDEX idx_scene_memories_session
    ON simulation_scene_memories(session_id);

CREATE INDEX idx_scene_memories_source_assistant
    ON simulation_scene_memories(source_assistant_message_id);

CREATE INDEX idx_scene_memories_session_alive
    ON simulation_scene_memories(session_id, user_deleted);
