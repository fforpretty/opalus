-- Workspace-global scratch notes (随记) and story briefs (简纲).
-- Application-scoped: no project_id (ADR-045).

CREATE TABLE scratch_notes (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_scratch_notes_sort ON scratch_notes (sort_order, updated_at DESC);

CREATE TABLE story_briefs (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL,
    premise_one_liner TEXT NOT NULL DEFAULT '',
    premise_paragraph TEXT NOT NULL DEFAULT '',
    inciting_incident TEXT NOT NULL DEFAULT '',
    first_turn TEXT NOT NULL DEFAULT '',
    midpoint TEXT NOT NULL DEFAULT '',
    lowest_point TEXT NOT NULL DEFAULT '',
    climax TEXT NOT NULL DEFAULT '',
    act_notes TEXT NOT NULL DEFAULT '',
    circle_you TEXT NOT NULL DEFAULT '',
    circle_need TEXT NOT NULL DEFAULT '',
    circle_go TEXT NOT NULL DEFAULT '',
    circle_search TEXT NOT NULL DEFAULT '',
    circle_find TEXT NOT NULL DEFAULT '',
    circle_take TEXT NOT NULL DEFAULT '',
    circle_return TEXT NOT NULL DEFAULT '',
    circle_change TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_story_briefs_sort ON story_briefs (sort_order, updated_at DESC);
