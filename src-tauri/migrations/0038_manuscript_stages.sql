-- Manuscript stages: project-wide chapter/volume snapshots with branch DAG (ADR-050).

CREATE TABLE manuscript_branches (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    name TEXT NOT NULL,
    head_stage_id TEXT,
    is_primary INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE
);

CREATE INDEX idx_manuscript_branches_project
    ON manuscript_branches (project_id);

CREATE TABLE manuscript_stages (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    parent_id TEXT,
    merge_parent_id TEXT,
    branch_id TEXT NOT NULL,
    title TEXT NOT NULL,
    chapter_count INTEGER NOT NULL DEFAULT 0,
    word_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    FOREIGN KEY (parent_id) REFERENCES manuscript_stages (id) ON DELETE CASCADE,
    FOREIGN KEY (merge_parent_id) REFERENCES manuscript_stages (id) ON DELETE SET NULL,
    FOREIGN KEY (branch_id) REFERENCES manuscript_branches (id) ON DELETE CASCADE
);

CREATE INDEX idx_manuscript_stages_project
    ON manuscript_stages (project_id, created_at);

CREATE INDEX idx_manuscript_stages_parent
    ON manuscript_stages (parent_id);

CREATE TABLE manuscript_stage_volumes (
    stage_id TEXT NOT NULL,
    volume_id TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    matter TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    PRIMARY KEY (stage_id, volume_id),
    FOREIGN KEY (stage_id) REFERENCES manuscript_stages (id) ON DELETE CASCADE
);

CREATE TABLE manuscript_stage_chapters (
    stage_id TEXT NOT NULL,
    chapter_id TEXT NOT NULL,
    volume_id TEXT,
    parent_id TEXT,
    title TEXT NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL,
    status TEXT NOT NULL,
    role TEXT,
    word_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (stage_id, chapter_id),
    FOREIGN KEY (stage_id) REFERENCES manuscript_stages (id) ON DELETE CASCADE
);

CREATE INDEX idx_manuscript_stage_chapters_stage
    ON manuscript_stage_chapters (stage_id, sort_order);

CREATE TABLE manuscript_project_state (
    project_id TEXT PRIMARY KEY NOT NULL,
    active_branch_id TEXT,
    based_on_stage_id TEXT,
    FOREIGN KEY (project_id) REFERENCES projects (id) ON DELETE CASCADE,
    FOREIGN KEY (active_branch_id) REFERENCES manuscript_branches (id) ON DELETE SET NULL,
    FOREIGN KEY (based_on_stage_id) REFERENCES manuscript_stages (id) ON DELETE SET NULL
);
