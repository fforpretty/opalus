-- Chapter body illustrations (ADR-046). Bytes live in SQLite so VACUUM/backup include them.

CREATE TABLE media_assets (
    id TEXT NOT NULL PRIMARY KEY,
    project_id TEXT NOT NULL,
    mime TEXT NOT NULL,
    byte_size INTEGER NOT NULL,
    sha256 TEXT NOT NULL,
    bytes BLOB NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE INDEX idx_media_assets_project ON media_assets (project_id);
CREATE UNIQUE INDEX idx_media_assets_project_sha ON media_assets (project_id, sha256);
