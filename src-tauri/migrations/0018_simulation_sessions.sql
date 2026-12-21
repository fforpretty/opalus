-- Story Simulation sessions, participants (with role snapshots), and messages.
-- Independent of Agent Runtime / agent_chat_sessions (Phase 1.1).

CREATE TABLE simulation_sessions (
    id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    title TEXT NOT NULL,
    status TEXT NOT NULL,
    scene_brief TEXT NOT NULL DEFAULT '',
    provider_model TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (id),
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    CHECK (mode IN ('character_rp', 'multi_rp', 'scene', 'interactive')),
    CHECK (status IN ('active', 'archived')),
    CHECK (length(trim(title)) > 0)
);

CREATE INDEX idx_simulation_sessions_project_updated
    ON simulation_sessions (project_id, updated_at DESC);

CREATE INDEX idx_simulation_sessions_project_status
    ON simulation_sessions (project_id, status);

CREATE TABLE simulation_participants (
    id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    knowledge_entry_id TEXT,
    display_name TEXT NOT NULL,
    snapshot_json TEXT NOT NULL,
    snapshot_entry_updated_at TEXT,
    role TEXT NOT NULL DEFAULT 'npc',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    PRIMARY KEY (id),
    FOREIGN KEY (session_id) REFERENCES simulation_sessions (id) ON DELETE CASCADE,
    CHECK (length(trim(display_name)) > 0),
    CHECK (role IN ('npc', 'user_avatar', 'narrator')),
    CHECK (length(trim(snapshot_json)) > 0)
);

-- Soft link to knowledge_entries: no FK, so deleting an entry keeps history.
CREATE UNIQUE INDEX idx_simulation_participants_session_entry
    ON simulation_participants (session_id, knowledge_entry_id)
    WHERE knowledge_entry_id IS NOT NULL;

CREATE INDEX idx_simulation_participants_session_sort
    ON simulation_participants (session_id, sort_order ASC, created_at ASC);

CREATE TABLE simulation_messages (
    id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    parent_message_id TEXT,
    seq INTEGER NOT NULL,
    speaker TEXT NOT NULL,
    participant_id TEXT,
    content TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (id),
    FOREIGN KEY (session_id) REFERENCES simulation_sessions (id) ON DELETE CASCADE,
    CHECK (seq >= 0),
    CHECK (speaker IN ('user', 'assistant', 'director', 'system')),
    CHECK (status IN ('pending', 'complete', 'cancelled', 'error'))
);

CREATE UNIQUE INDEX idx_simulation_messages_session_seq
    ON simulation_messages (session_id, seq);

CREATE INDEX idx_simulation_messages_session_created
    ON simulation_messages (session_id, created_at ASC);
