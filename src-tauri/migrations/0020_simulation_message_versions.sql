-- Phase 1.5.4: assistant response versions (Regenerate).
-- Sibling siblings share response_group_id; only one active assistant per group.
-- Existing rows backfill to group=id, version_index=1, is_active_version=1.

ALTER TABLE simulation_messages ADD COLUMN response_group_id TEXT;
ALTER TABLE simulation_messages ADD COLUMN version_index INTEGER NOT NULL DEFAULT 1;
ALTER TABLE simulation_messages ADD COLUMN is_active_version INTEGER NOT NULL DEFAULT 1;

UPDATE simulation_messages
SET response_group_id = id
WHERE response_group_id IS NULL OR trim(response_group_id) = '';

CREATE INDEX idx_simulation_messages_response_group
    ON simulation_messages (session_id, response_group_id, version_index ASC);

-- At most one active assistant row per response group (pending regenerates stay inactive).
CREATE UNIQUE INDEX idx_simulation_messages_active_version
    ON simulation_messages (response_group_id)
    WHERE speaker = 'assistant' AND is_active_version = 1;
