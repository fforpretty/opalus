-- Phase 1.5.1: session-level director instructions (separate from scene_brief).

ALTER TABLE simulation_sessions
    ADD COLUMN session_instructions TEXT NOT NULL DEFAULT '';
