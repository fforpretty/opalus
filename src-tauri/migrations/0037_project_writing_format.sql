-- Project writing format: book (front/body/back) vs web_serial (body only).
-- Existing rows default to book (matches prior ensure_book_sections behavior).

ALTER TABLE projects ADD COLUMN writing_format TEXT NOT NULL DEFAULT 'book';

UPDATE projects
SET writing_format = 'book'
WHERE writing_format IS NULL
   OR writing_format NOT IN ('book', 'web_serial');
