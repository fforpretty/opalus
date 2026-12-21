-- Phase 2.2.2: widen scene memory origin CHECK for AI extract / confirm.
-- Rebuild table (SQLite cannot ALTER CHECK in place). FK briefly OFF in db.rs.

CREATE TABLE simulation_scene_memories_new (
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
        CHECK (origin IN (
            'user_created',
            'user_edited',
            'ai_auto',
            'ai_confirmed',
            'user_confirmed'
        )),
    user_deleted INTEGER NOT NULL DEFAULT 0
        CHECK (user_deleted IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES simulation_sessions(id) ON DELETE CASCADE
);

INSERT INTO simulation_scene_memories_new (
    id, session_id, kind, content, subject,
    source_assistant_message_id, source_response_group_id, source_user_message_id,
    origin, user_deleted, created_at, updated_at
)
SELECT
    id, session_id, kind, content, subject,
    source_assistant_message_id, source_response_group_id, source_user_message_id,
    origin, user_deleted, created_at, updated_at
FROM simulation_scene_memories;

DROP TABLE simulation_scene_memories;
ALTER TABLE simulation_scene_memories_new RENAME TO simulation_scene_memories;

CREATE INDEX idx_scene_memories_session
    ON simulation_scene_memories(session_id);

CREATE INDEX idx_scene_memories_source_assistant
    ON simulation_scene_memories(source_assistant_message_id);

CREATE INDEX idx_scene_memories_session_alive
    ON simulation_scene_memories(session_id, user_deleted);

-- Dedup helper: same source + exact content (includes tombstones).
CREATE INDEX idx_scene_memories_source_content
    ON simulation_scene_memories(session_id, source_assistant_message_id, content);
