-- Phase 2.0: Scene Simulation V1 scene configuration (JSON on session).
-- Non-scene sessions keep '{}'. Missing fields deserialize as empty strings.

ALTER TABLE simulation_sessions
    ADD COLUMN scene_config_json TEXT NOT NULL DEFAULT '{}';
