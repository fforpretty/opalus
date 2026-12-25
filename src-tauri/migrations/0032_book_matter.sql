-- Book anatomy: front / body / back matter volumes + chapter publishing roles.
ALTER TABLE volumes ADD COLUMN matter TEXT NOT NULL DEFAULT 'body';
ALTER TABLE chapters ADD COLUMN role TEXT NULL;

CREATE INDEX idx_volumes_project_matter ON volumes (project_id, matter);
