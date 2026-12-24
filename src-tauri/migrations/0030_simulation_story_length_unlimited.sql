-- Phase 2.3.4: allow `unlimited` story length + hard char caps (app-enforced).
-- Rebuild table to extend CHECK (SQLite cannot ALTER CHECK in place).
-- Applied with foreign_keys briefly OFF (see db.rs) so child FKs survive DROP/RENAME.

CREATE TABLE simulation_sessions_new (
    id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    title TEXT NOT NULL,
    status TEXT NOT NULL,
    scene_brief TEXT NOT NULL DEFAULT '',
    provider_model TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    session_instructions TEXT NOT NULL DEFAULT '',
    scene_config_json TEXT NOT NULL DEFAULT '{}',
    memory_mode TEXT NOT NULL DEFAULT 'inherit',
    story_length TEXT NOT NULL DEFAULT 'medium',
    PRIMARY KEY (id),
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    CHECK (mode IN ('character_rp', 'multi_rp', 'roleplay', 'scene', 'interactive')),
    CHECK (status IN ('active', 'archived')),
    CHECK (length(trim(title)) > 0),
    CHECK (memory_mode IN ('inherit', 'auto', 'hybrid', 'off')),
    CHECK (story_length IN ('short', 'medium', 'long', 'unlimited'))
);

INSERT INTO simulation_sessions_new (
    id,
    project_id,
    mode,
    title,
    status,
    scene_brief,
    provider_model,
    created_at,
    updated_at,
    session_instructions,
    scene_config_json,
    memory_mode,
    story_length
)
SELECT
    id,
    project_id,
    mode,
    title,
    status,
    scene_brief,
    provider_model,
    created_at,
    updated_at,
    session_instructions,
    scene_config_json,
    memory_mode,
    story_length
FROM simulation_sessions;

DROP TABLE simulation_sessions;

ALTER TABLE simulation_sessions_new RENAME TO simulation_sessions;

CREATE INDEX idx_simulation_sessions_project_updated
    ON simulation_sessions (project_id, updated_at DESC);

CREATE INDEX idx_simulation_sessions_project_status
    ON simulation_sessions (project_id, status);
