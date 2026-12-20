-- Legacy global built-in knowledge types become per-project defaults.
-- Remap + clone is performed in Rust (db.rs) for this version; SQL only drops the
-- builtin-name unique index once clones are done (also done in Rust for safety).
-- This file is intentionally a no-op placeholder so schema_migrations records the version.
SELECT 1;
