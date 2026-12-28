-- Rebuild story_briefs around four classic story-kernel fields (ADR-045 revised).

CREATE TABLE story_briefs_new (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL,
    core_desire TEXT NOT NULL DEFAULT '',
    core_event TEXT NOT NULL DEFAULT '',
    core_midpoint TEXT NOT NULL DEFAULT '',
    core_ending TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT INTO story_briefs_new (
    id, title, core_desire, core_event, core_midpoint, core_ending,
    sort_order, created_at, updated_at
)
SELECT
    id,
    title,
    '',
    '',
    '',
    '',
    sort_order,
    created_at,
    updated_at
FROM story_briefs;

DROP TABLE story_briefs;

ALTER TABLE story_briefs_new RENAME TO story_briefs;

CREATE INDEX idx_story_briefs_sort ON story_briefs (sort_order, updated_at DESC);
