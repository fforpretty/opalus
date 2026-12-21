-- Phase 1.7: sync is_active_version so each active assistant's linked user/director
-- (via parent_message_id) is the active input revision for that turn.
-- Association itself is parent_message_id (no new columns). Rows without a
-- resolvable parent are left unchanged — we do not invent links.

-- Deactivate user rows that are not the parent of the group's active assistant.
UPDATE simulation_messages
SET is_active_version = 0
WHERE speaker = 'user'
  AND is_active_version = 1
  AND id NOT IN (
    SELECT a.parent_message_id
    FROM simulation_messages a
    WHERE a.speaker = 'assistant'
      AND a.is_active_version = 1
      AND a.status = 'complete'
      AND a.parent_message_id IS NOT NULL
  )
  AND response_group_id IN (
    SELECT u.response_group_id
    FROM simulation_messages u
    INNER JOIN simulation_messages a
      ON a.parent_message_id = u.id
    WHERE a.speaker = 'assistant'
      AND a.is_active_version = 1
      AND a.status = 'complete'
  );

-- Activate the user parent of each active complete assistant.
UPDATE simulation_messages
SET is_active_version = 1
WHERE speaker = 'user'
  AND status = 'complete'
  AND id IN (
    SELECT a.parent_message_id
    FROM simulation_messages a
    WHERE a.speaker = 'assistant'
      AND a.is_active_version = 1
      AND a.status = 'complete'
      AND a.parent_message_id IS NOT NULL
  );

-- Deactivate director rows that are not parent of an active user.
UPDATE simulation_messages
SET is_active_version = 0
WHERE speaker = 'director'
  AND is_active_version = 1
  AND id NOT IN (
    SELECT u.parent_message_id
    FROM simulation_messages u
    WHERE u.speaker = 'user'
      AND u.is_active_version = 1
      AND u.status = 'complete'
      AND u.parent_message_id IS NOT NULL
  )
  AND response_group_id IN (
    SELECT d.response_group_id
    FROM simulation_messages d
    INNER JOIN simulation_messages u
      ON u.parent_message_id = d.id
    WHERE u.speaker = 'user'
      AND u.is_active_version = 1
      AND u.status = 'complete'
  );

-- Activate director parents of active users.
UPDATE simulation_messages
SET is_active_version = 1
WHERE speaker = 'director'
  AND status = 'complete'
  AND id IN (
    SELECT u.parent_message_id
    FROM simulation_messages u
    WHERE u.speaker = 'user'
      AND u.is_active_version = 1
      AND u.status = 'complete'
      AND u.parent_message_id IS NOT NULL
  );
