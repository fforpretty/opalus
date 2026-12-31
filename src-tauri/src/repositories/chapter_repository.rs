use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::{Chapter, ChapterRole, ChapterStatus, ChapterSummary, VolumeMatter};

pub fn list_summaries_by_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<ChapterSummary>, AppError> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.project_id, c.volume_id, c.parent_id, c.title, c.sort_order, c.status,
                c.role, COALESCE(v.matter, 'body'), c.word_count, c.created_at, c.updated_at
         FROM chapters c
         LEFT JOIN volumes v ON v.id = c.volume_id
         WHERE c.project_id = ?1
         ORDER BY CASE COALESCE(v.matter, 'body')
             WHEN 'front' THEN 0
             WHEN 'body' THEN 1
             ELSE 2
         END ASC,
         CASE WHEN c.volume_id IS NULL THEN 0 ELSE 1 END ASC,
         COALESCE(v.sort_order, 0) ASC,
         c.parent_id IS NOT NULL, c.parent_id ASC, c.sort_order ASC, c.title ASC",
    )?;
    let rows = statement.query_map([project_id], map_chapter_summary)?;
    let mut chapters = Vec::new();
    for row in rows {
        chapters.push(row?);
    }
    Ok(chapters)
}

pub fn get_by_id(connection: &Connection, id: &str) -> Result<Option<Chapter>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                    role, word_count, created_at, updated_at
             FROM chapters
             WHERE id = ?1",
            [id],
            map_chapter,
        )
        .optional()
        .map_err(AppError::from)
}

/// Full chapter rows for a project (includes Markdown bodies). Used by manuscript stages.
pub fn list_full_by_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<Chapter>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                role, word_count, created_at, updated_at
         FROM chapters
         WHERE project_id = ?1
         ORDER BY sort_order ASC, title ASC",
    )?;
    let rows = statement.query_map([project_id], map_chapter)?;
    let mut chapters = Vec::new();
    for row in rows {
        chapters.push(row?);
    }
    Ok(chapters)
}

pub fn get_matter_for_chapter(
    connection: &Connection,
    chapter_id: &str,
) -> Result<VolumeMatter, AppError> {
    let matter_raw: String = connection.query_row(
        "SELECT COALESCE(v.matter, 'body')
         FROM chapters c
         LEFT JOIN volumes v ON v.id = c.volume_id
         WHERE c.id = ?1",
        [chapter_id],
        |row| row.get(0),
    )?;
    VolumeMatter::parse(&matter_raw).ok_or_else(|| {
        AppError::Validation(format!("invalid volume matter for chapter: {chapter_id}"))
    })
}

pub fn find_by_role(
    connection: &Connection,
    project_id: &str,
    role: ChapterRole,
) -> Result<Option<Chapter>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                    role, word_count, created_at, updated_at
             FROM chapters
             WHERE project_id = ?1 AND role = ?2
             ORDER BY sort_order ASC, title ASC
             LIMIT 1",
            params![project_id, role.as_str()],
            map_chapter,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn next_sort_order(
    connection: &Connection,
    volume_id: Option<&str>,
    parent_id: Option<&str>,
) -> Result<i64, AppError> {
    let max: Option<i64> = match (volume_id, parent_id) {
        (Some(volume), Some(parent)) => connection.query_row(
            "SELECT MAX(sort_order) FROM chapters WHERE volume_id = ?1 AND parent_id = ?2",
            params![volume, parent],
            |row| row.get(0),
        )?,
        (Some(volume), None) => connection.query_row(
            "SELECT MAX(sort_order) FROM chapters WHERE volume_id = ?1 AND parent_id IS NULL",
            [volume],
            |row| row.get(0),
        )?,
        (None, Some(parent)) => connection.query_row(
            "SELECT MAX(sort_order) FROM chapters WHERE volume_id IS NULL AND parent_id = ?1",
            [parent],
            |row| row.get(0),
        )?,
        (None, None) => connection.query_row(
            "SELECT MAX(sort_order) FROM chapters WHERE volume_id IS NULL AND parent_id IS NULL",
            [],
            |row| row.get(0),
        )?,
    };
    Ok(max.unwrap_or(-1) + 1)
}

/// Full sibling chapter rows (includes `content`). Prefer [`list_sibling_sort_rows`] for reordering.
pub fn list_siblings(
    connection: &Connection,
    volume_id: Option<&str>,
    parent_id: Option<&str>,
) -> Result<Vec<Chapter>, AppError> {
    let mut chapters = Vec::new();
    match (volume_id, parent_id) {
        (Some(volume), Some(parent)) => {
            let mut statement = connection.prepare(
                "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                        role, word_count, created_at, updated_at
                 FROM chapters
                 WHERE volume_id = ?1 AND parent_id = ?2
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map(params![volume, parent], map_chapter)? {
                chapters.push(row?);
            }
        }
        (Some(volume), None) => {
            let mut statement = connection.prepare(
                "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                        role, word_count, created_at, updated_at
                 FROM chapters
                 WHERE volume_id = ?1 AND parent_id IS NULL
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([volume], map_chapter)? {
                chapters.push(row?);
            }
        }
        (None, Some(parent)) => {
            let mut statement = connection.prepare(
                "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                        role, word_count, created_at, updated_at
                 FROM chapters
                 WHERE volume_id IS NULL AND parent_id = ?1
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([parent], map_chapter)? {
                chapters.push(row?);
            }
        }
        (None, None) => {
            let mut statement = connection.prepare(
                "SELECT id, project_id, volume_id, parent_id, title, content, sort_order, status,
                        role, word_count, created_at, updated_at
                 FROM chapters
                 WHERE volume_id IS NULL AND parent_id IS NULL
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([], map_chapter)? {
                chapters.push(row?);
            }
        }
    }
    Ok(chapters)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingSortRow {
    pub id: String,
    pub sort_order: i64,
}

pub fn list_sibling_sort_rows(
    connection: &Connection,
    volume_id: Option<&str>,
    parent_id: Option<&str>,
) -> Result<Vec<SiblingSortRow>, AppError> {
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<SiblingSortRow> {
        Ok(SiblingSortRow {
            id: row.get(0)?,
            sort_order: row.get(1)?,
        })
    };

    let mut siblings = Vec::new();
    match (volume_id, parent_id) {
        (Some(volume), Some(parent)) => {
            let mut statement = connection.prepare(
                "SELECT id, sort_order
                 FROM chapters
                 WHERE volume_id = ?1 AND parent_id = ?2
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map(params![volume, parent], map_row)? {
                siblings.push(row?);
            }
        }
        (Some(volume), None) => {
            let mut statement = connection.prepare(
                "SELECT id, sort_order
                 FROM chapters
                 WHERE volume_id = ?1 AND parent_id IS NULL
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([volume], map_row)? {
                siblings.push(row?);
            }
        }
        (None, Some(parent)) => {
            let mut statement = connection.prepare(
                "SELECT id, sort_order
                 FROM chapters
                 WHERE volume_id IS NULL AND parent_id = ?1
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([parent], map_row)? {
                siblings.push(row?);
            }
        }
        (None, None) => {
            let mut statement = connection.prepare(
                "SELECT id, sort_order
                 FROM chapters
                 WHERE volume_id IS NULL AND parent_id IS NULL
                 ORDER BY sort_order ASC, title ASC",
            )?;
            for row in statement.query_map([], map_row)? {
                siblings.push(row?);
            }
        }
    }
    Ok(siblings)
}

pub fn insert(connection: &Connection, chapter: &Chapter) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO chapters (
            id, project_id, volume_id, parent_id, title, content, sort_order, status,
            role, word_count, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            chapter.id,
            chapter.project_id,
            chapter.volume_id,
            chapter.parent_id,
            chapter.title,
            chapter.content,
            chapter.sort_order,
            chapter.status.as_str(),
            chapter.role.map(|r| r.as_str()),
            chapter.word_count,
            chapter.created_at,
            chapter.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_title_and_parent(connection: &Connection, chapter: &Chapter) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE chapters
         SET title = ?2, parent_id = ?3, updated_at = ?4
         WHERE id = ?1",
        params![
            chapter.id,
            chapter.title,
            chapter.parent_id,
            chapter.updated_at
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "chapter not found: {}",
            chapter.id
        )));
    }
    Ok(())
}

pub fn update_content(
    connection: &Connection,
    id: &str,
    content: &str,
    word_count: i64,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE chapters
         SET content = ?2, word_count = ?3, updated_at = ?4
         WHERE id = ?1",
        params![id, content, word_count, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("chapter not found: {id}")));
    }
    Ok(())
}

pub fn unicode_char_count(content: &str) -> i64 {
    content.chars().count() as i64
}

pub fn backfill_word_counts(connection: &Connection) -> Result<u64, AppError> {
    let mut stmt = connection.prepare("SELECT id, content FROM chapters")?;
    let rows = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let content: String = row.get(1)?;
        Ok((id, content))
    })?;

    let mut updated = 0u64;
    for row in rows {
        let (id, content) = row?;
        let count = unicode_char_count(&content);
        let changed = connection.execute(
            "UPDATE chapters SET word_count = ?2 WHERE id = ?1 AND word_count != ?2",
            params![id, count],
        )?;
        updated += changed as u64;
    }
    Ok(updated)
}

pub fn set_sort_order(
    connection: &Connection,
    id: &str,
    sort_order: i64,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE chapters SET sort_order = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, sort_order, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("chapter not found: {id}")));
    }
    Ok(())
}

pub fn set_parent(
    connection: &Connection,
    id: &str,
    parent_id: Option<&str>,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE chapters SET parent_id = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, parent_id, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("chapter not found: {id}")));
    }
    Ok(())
}

pub fn set_role(
    connection: &Connection,
    id: &str,
    role: Option<ChapterRole>,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE chapters SET role = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, role.map(|r| r.as_str()), updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("chapter not found: {id}")));
    }
    Ok(())
}

/// Set `volume_id` for a chapter and all of its descendants (`None` = independent body).
pub fn set_volume_for_subtree(
    connection: &Connection,
    root_id: &str,
    volume_id: Option<&str>,
    updated_at: &str,
) -> Result<(), AppError> {
    connection.execute(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM chapters WHERE id = ?1
            UNION ALL
            SELECT c.id FROM chapters c
            INNER JOIN subtree s ON c.parent_id = s.id
         )
         UPDATE chapters
         SET volume_id = ?2, updated_at = ?3
         WHERE id IN (SELECT id FROM subtree)",
        params![root_id, volume_id, updated_at],
    )?;
    Ok(())
}

pub fn clear_roles_for_subtree(
    connection: &Connection,
    root_id: &str,
    updated_at: &str,
) -> Result<(), AppError> {
    connection.execute(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM chapters WHERE id = ?1
            UNION ALL
            SELECT c.id FROM chapters c
            INNER JOIN subtree s ON c.parent_id = s.id
         )
         UPDATE chapters
         SET role = NULL, updated_at = ?2
         WHERE id IN (SELECT id FROM subtree)",
        params![root_id, updated_at],
    )?;
    Ok(())
}

pub fn delete(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM chapters WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("chapter not found: {id}")));
    }
    Ok(())
}

pub fn count_subtree(connection: &Connection, id: &str) -> Result<i64, AppError> {
    let count: i64 = connection.query_row(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM chapters WHERE id = ?1
            UNION ALL
            SELECT c.id FROM chapters c
            INNER JOIN subtree s ON c.parent_id = s.id
         )
         SELECT COUNT(*) FROM subtree",
        [id],
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn is_descendant(
    connection: &Connection,
    ancestor_id: &str,
    maybe_descendant_id: &str,
) -> Result<bool, AppError> {
    let found: i64 = connection.query_row(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM chapters WHERE id = ?1
            UNION ALL
            SELECT c.id FROM chapters c
            INNER JOIN subtree s ON c.parent_id = s.id
         )
         SELECT EXISTS(SELECT 1 FROM subtree WHERE id = ?2)",
        params![ancestor_id, maybe_descendant_id],
        |row| row.get(0),
    )?;
    Ok(found != 0)
}

fn map_chapter(row: &rusqlite::Row<'_>) -> rusqlite::Result<Chapter> {
    let status_raw: String = row.get(7)?;
    let status = parse_status(status_raw, 7)?;
    let role = parse_role(row.get::<_, Option<String>>(8)?, 8)?;

    Ok(Chapter {
        id: row.get(0)?,
        project_id: row.get(1)?,
        volume_id: row.get(2)?,
        parent_id: row.get(3)?,
        title: row.get(4)?,
        content: row.get(5)?,
        sort_order: row.get(6)?,
        status,
        role,
        word_count: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn map_chapter_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<ChapterSummary> {
    let status_raw: String = row.get(6)?;
    let status = parse_status(status_raw, 6)?;
    let role = parse_role(row.get::<_, Option<String>>(7)?, 7)?;
    let matter_raw: String = row.get(8)?;
    let matter = VolumeMatter::parse(&matter_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            8,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid volume matter: {matter_raw}"),
            )),
        )
    })?;

    Ok(ChapterSummary {
        id: row.get(0)?,
        project_id: row.get(1)?,
        volume_id: row.get(2)?,
        parent_id: row.get(3)?,
        title: row.get(4)?,
        sort_order: row.get(5)?,
        status,
        role,
        matter,
        word_count: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn parse_status(status_raw: String, column: usize) -> rusqlite::Result<ChapterStatus> {
    ChapterStatus::parse(&status_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            column,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid chapter status: {status_raw}"),
            )),
        )
    })
}

fn parse_role(
    role_raw: Option<String>,
    column: usize,
) -> rusqlite::Result<Option<ChapterRole>> {
    match role_raw {
        None => Ok(None),
        Some(raw) if raw.is_empty() => Ok(None),
        Some(raw) => ChapterRole::parse(&raw).map(Some).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                column,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid chapter role: {raw}"),
                )),
            )
        }),
    }
}
