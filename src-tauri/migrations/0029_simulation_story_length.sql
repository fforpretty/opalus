-- Phase 2.3.1: Scene Session story length (expected scale / future memory strategy tier).
-- Roleplay sessions keep the default; only Scene reads/uses this field in later phases.
-- Old rows receive medium via DEFAULT.

ALTER TABLE simulation_sessions
    ADD COLUMN story_length TEXT NOT NULL DEFAULT 'medium'
    CHECK (story_length IN ('short', 'medium', 'long'));
