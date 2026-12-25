-- Allow body chapters without a volume (independent manuscripts).
-- Rebuild chapters: volume_id nullable; parent FK simplified to parent_id only.
-- Applied with foreign_keys briefly OFF (see db.rs).

CREATE TABLE chapters_new (
    id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    volume_id TEXT,
    parent_id TEXT,
    title TEXT NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft',
    role TEXT,
    word_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (id),
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    FOREIGN KEY (volume_id, project_id)
        REFERENCES volumes (id, project_id)
        ON DELETE CASCADE,
    FOREIGN KEY (parent_id) REFERENCES chapters_new (id) ON DELETE CASCADE
);

INSERT INTO chapters_new (
    id, project_id, volume_id, parent_id, title, content, sort_order, status,
    role, word_count, created_at, updated_at
)
SELECT
    id, project_id, volume_id, parent_id, title, content, sort_order, status,
    role, word_count, created_at, updated_at
FROM chapters;

DROP TABLE chapters;
ALTER TABLE chapters_new RENAME TO chapters;

CREATE INDEX idx_chapters_volume_parent_sort
    ON chapters (volume_id, parent_id, sort_order);

CREATE INDEX idx_chapters_project ON chapters (project_id);

CREATE INDEX idx_chapters_project_root
    ON chapters (project_id, sort_order)
    WHERE volume_id IS NULL AND parent_id IS NULL;
