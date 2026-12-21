-- Phase 2.2.1: Scene Memory session override mode.
-- Roleplay sessions keep the default; only Scene reads/uses this field.
-- inherit = use global default (localStorage); auto/hybrid are config-only in 2.2.1
-- (no AI extraction yet); off disables memory injection.

ALTER TABLE simulation_sessions
    ADD COLUMN memory_mode TEXT NOT NULL DEFAULT 'inherit'
    CHECK (memory_mode IN ('inherit', 'auto', 'hybrid', 'off'));
