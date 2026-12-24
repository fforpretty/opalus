-- At most one user_avatar participant per simulation session (Roleplay player identity).
CREATE UNIQUE INDEX IF NOT EXISTS idx_simulation_participants_session_user_avatar
    ON simulation_participants (session_id)
    WHERE role = 'user_avatar';
