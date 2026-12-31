use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::{
    Chapter, ChapterRole, ChapterStatus, ManuscriptBranch, ManuscriptProjectState, Volume,
    VolumeMatter,
};

#[derive(Debug, Clone)]
pub struct StageRow {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub merge_parent_id: Option<String>,
    pub branch_id: String,
    pub title: String,
    pub chapter_count: i64,
    pub word_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct StageVolumeRow {
    pub volume_id: String,
    pub title: String,
    pub description: String,
    pub matter: VolumeMatter,
    pub sort_order: i64,
}

#[derive(Debug, Clone)]
pub struct StageChapterRow {
    pub chapter_id: String,
    pub volume_id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub content: String,
    pub sort_order: i64,
    pub status: ChapterStatus,
    pub role: Option<ChapterRole>,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

pub const STAGE_LIMIT_PER_PROJECT: i64 = 100;

pub fn count_stages(connection: &Connection, project_id: &str) -> Result<i64, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM manuscript_stages WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn get_state(
    connection: &Connection,
    project_id: &str,
) -> Result<Option<ManuscriptProjectState>, AppError> {
    connection
        .query_row(
            "SELECT project_id, active_branch_id, based_on_stage_id
             FROM manuscript_project_state
             WHERE project_id = ?1",
            [project_id],
            |row| {
                Ok(ManuscriptProjectState {
                    project_id: row.get(0)?,
                    active_branch_id: row.get(1)?,
                    based_on_stage_id: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(AppError::from)
}

pub fn upsert_state(
    connection: &Connection,
    state: &ManuscriptProjectState,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO manuscript_project_state (project_id, active_branch_id, based_on_stage_id)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(project_id) DO UPDATE SET
           active_branch_id = excluded.active_branch_id,
           based_on_stage_id = excluded.based_on_stage_id",
        params![
            state.project_id,
            state.active_branch_id,
            state.based_on_stage_id
        ],
    )?;
    Ok(())
}

pub fn list_branches(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<ManuscriptBranch>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, name, head_stage_id, is_primary, created_at
         FROM manuscript_branches
         WHERE project_id = ?1
         ORDER BY is_primary DESC, created_at ASC, name ASC",
    )?;
    let rows = statement.query_map([project_id], |row| {
        let is_primary: i64 = row.get(4)?;
        Ok(ManuscriptBranch {
            id: row.get(0)?,
            project_id: row.get(1)?,
            name: row.get(2)?,
            head_stage_id: row.get(3)?,
            is_primary: is_primary != 0,
            created_at: row.get(5)?,
        })
    })?;
    let mut branches = Vec::new();
    for row in rows {
        branches.push(row?);
    }
    Ok(branches)
}

pub fn get_branch(
    connection: &Connection,
    branch_id: &str,
) -> Result<Option<ManuscriptBranch>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, name, head_stage_id, is_primary, created_at
             FROM manuscript_branches
             WHERE id = ?1",
            [branch_id],
            |row| {
                let is_primary: i64 = row.get(4)?;
                Ok(ManuscriptBranch {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                    head_stage_id: row.get(3)?,
                    is_primary: is_primary != 0,
                    created_at: row.get(5)?,
                })
            },
        )
        .optional()
        .map_err(AppError::from)
}

pub fn insert_branch(connection: &Connection, branch: &ManuscriptBranch) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO manuscript_branches
            (id, project_id, name, head_stage_id, is_primary, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            branch.id,
            branch.project_id,
            branch.name,
            branch.head_stage_id,
            if branch.is_primary { 1 } else { 0 },
            branch.created_at
        ],
    )?;
    Ok(())
}

pub fn set_branch_head(
    connection: &Connection,
    branch_id: &str,
    head_stage_id: Option<&str>,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE manuscript_branches SET head_stage_id = ?2 WHERE id = ?1",
        params![branch_id, head_stage_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "manuscript branch not found: {branch_id}"
        )));
    }
    Ok(())
}

pub fn count_stages_for_branch(
    connection: &Connection,
    branch_id: &str,
) -> Result<i64, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM manuscript_stages WHERE branch_id = ?1",
        [branch_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn delete_branch(connection: &Connection, branch_id: &str) -> Result<(), AppError> {
    let changed =
        connection.execute("DELETE FROM manuscript_branches WHERE id = ?1", [branch_id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "manuscript branch not found: {branch_id}"
        )));
    }
    Ok(())
}

pub fn list_stages(connection: &Connection, project_id: &str) -> Result<Vec<StageRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, parent_id, merge_parent_id, branch_id, title,
                chapter_count, word_count, created_at
         FROM manuscript_stages
         WHERE project_id = ?1
         ORDER BY created_at ASC",
    )?;
    let rows = statement.query_map([project_id], map_stage)?;
    let mut stages = Vec::new();
    for row in rows {
        stages.push(row?);
    }
    Ok(stages)
}

pub fn get_stage(connection: &Connection, stage_id: &str) -> Result<Option<StageRow>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, parent_id, merge_parent_id, branch_id, title,
                    chapter_count, word_count, created_at
             FROM manuscript_stages
             WHERE id = ?1",
            [stage_id],
            map_stage,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn count_children(connection: &Connection, stage_id: &str) -> Result<i64, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM manuscript_stages
         WHERE parent_id = ?1 OR merge_parent_id = ?1",
        [stage_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

pub fn insert_stage(connection: &Connection, stage: &StageRow) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO manuscript_stages
            (id, project_id, parent_id, merge_parent_id, branch_id, title,
             chapter_count, word_count, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            stage.id,
            stage.project_id,
            stage.parent_id,
            stage.merge_parent_id,
            stage.branch_id,
            stage.title,
            stage.chapter_count,
            stage.word_count,
            stage.created_at
        ],
    )?;
    Ok(())
}

pub fn update_stage_title(
    connection: &Connection,
    stage_id: &str,
    title: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE manuscript_stages SET title = ?2 WHERE id = ?1",
        params![stage_id, title],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "manuscript stage not found: {stage_id}"
        )));
    }
    Ok(())
}

pub fn delete_stage(connection: &Connection, stage_id: &str) -> Result<(), AppError> {
    let changed = connection.execute(
        "DELETE FROM manuscript_stages WHERE id = ?1",
        [stage_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "manuscript stage not found: {stage_id}"
        )));
    }
    Ok(())
}

pub fn list_descendant_ids(
    connection: &Connection,
    stage_id: &str,
) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id FROM manuscript_stages WHERE id = ?1
            UNION
            SELECT s.id FROM manuscript_stages s
            INNER JOIN subtree t ON s.parent_id = t.id OR s.merge_parent_id = t.id
         )
         SELECT id FROM subtree WHERE id != ?1",
    )?;
    let rows = statement.query_map([stage_id], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(row?);
    }
    Ok(ids)
}

pub fn insert_stage_volume(
    connection: &Connection,
    stage_id: &str,
    volume: &Volume,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO manuscript_stage_volumes
            (stage_id, volume_id, title, description, matter, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            stage_id,
            volume.id,
            volume.title,
            volume.description,
            volume.matter.as_str(),
            volume.sort_order
        ],
    )?;
    Ok(())
}

pub fn insert_stage_chapter(
    connection: &Connection,
    stage_id: &str,
    chapter: &Chapter,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO manuscript_stage_chapters
            (stage_id, chapter_id, volume_id, parent_id, title, content, sort_order,
             status, role, word_count, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            stage_id,
            chapter.id,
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

pub fn list_stage_volumes(
    connection: &Connection,
    stage_id: &str,
) -> Result<Vec<StageVolumeRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT volume_id, title, description, matter, sort_order
         FROM manuscript_stage_volumes
         WHERE stage_id = ?1
         ORDER BY sort_order ASC, title ASC",
    )?;
    let rows = statement.query_map([stage_id], |row| {
        let matter_raw: String = row.get(3)?;
        let matter = VolumeMatter::parse(&matter_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid matter: {matter_raw}"),
                )),
            )
        })?;
        Ok(StageVolumeRow {
            volume_id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            matter,
            sort_order: row.get(4)?,
        })
    })?;
    let mut volumes = Vec::new();
    for row in rows {
        volumes.push(row?);
    }
    Ok(volumes)
}

pub fn list_stage_chapters(
    connection: &Connection,
    stage_id: &str,
) -> Result<Vec<StageChapterRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT chapter_id, volume_id, parent_id, title, content, sort_order, status, role,
                word_count, created_at, updated_at
         FROM manuscript_stage_chapters
         WHERE stage_id = ?1
         ORDER BY sort_order ASC, title ASC",
    )?;
    let rows = statement.query_map([stage_id], map_stage_chapter)?;
    let mut chapters = Vec::new();
    for row in rows {
        chapters.push(row?);
    }
    Ok(chapters)
}

pub fn get_stage_chapter(
    connection: &Connection,
    stage_id: &str,
    chapter_id: &str,
) -> Result<Option<StageChapterRow>, AppError> {
    connection
        .query_row(
            "SELECT chapter_id, volume_id, parent_id, title, content, sort_order, status, role,
                    word_count, created_at, updated_at
             FROM manuscript_stage_chapters
             WHERE stage_id = ?1 AND chapter_id = ?2",
            params![stage_id, chapter_id],
            map_stage_chapter,
        )
        .optional()
        .map_err(AppError::from)
}

fn map_stage(row: &rusqlite::Row<'_>) -> rusqlite::Result<StageRow> {
    Ok(StageRow {
        id: row.get(0)?,
        project_id: row.get(1)?,
        parent_id: row.get(2)?,
        merge_parent_id: row.get(3)?,
        branch_id: row.get(4)?,
        title: row.get(5)?,
        chapter_count: row.get(6)?,
        word_count: row.get(7)?,
        created_at: row.get(8)?,
    })
}

fn map_stage_chapter(row: &rusqlite::Row<'_>) -> rusqlite::Result<StageChapterRow> {
    let status_raw: String = row.get(6)?;
    let status = ChapterStatus::parse(&status_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            6,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid chapter status: {status_raw}"),
            )),
        )
    })?;
    let role_raw: Option<String> = row.get(7)?;
    let role = match role_raw.as_deref() {
        None => None,
        Some(raw) => Some(ChapterRole::parse(raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                7,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid chapter role: {raw}"),
                )),
            )
        })?),
    };
    Ok(StageChapterRow {
        chapter_id: row.get(0)?,
        volume_id: row.get(1)?,
        parent_id: row.get(2)?,
        title: row.get(3)?,
        content: row.get(4)?,
        sort_order: row.get(5)?,
        status,
        role,
        word_count: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}
