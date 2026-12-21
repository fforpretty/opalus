-- Phase 1.5.5: active-version uniqueness for user/director input revisions (Edit & Resend).
-- Existing rows already use response_group_id = id with a single active version.

CREATE UNIQUE INDEX idx_simulation_messages_active_user_version
    ON simulation_messages (response_group_id)
    WHERE speaker = 'user' AND is_active_version = 1;

CREATE UNIQUE INDEX idx_simulation_messages_active_director_version
    ON simulation_messages (response_group_id)
    WHERE speaker = 'director' AND is_active_version = 1;
