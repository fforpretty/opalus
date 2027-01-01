//! Shared manuscript section assembly for PDF / DOCX export.

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::{ChapterSummary, Volume, VolumeMatter, WritingFormat};
use crate::services::{chapter_service, project_guard, project_service, volume_service};

/// One exportable block: chapter (or matter page) heading + Markdown body.
#[derive(Debug, Clone)]
pub struct ExportSection {
    pub heading: String,
    pub body: String,
    /// Nesting depth in the outline tree (0 = top-level chapter under its volume).
    pub depth: u8,
}

pub fn assemble_project(
    connection: &Connection,
    project_id: &str,
) -> Result<(String, Vec<ExportSection>), AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let project = project_service::get_project(connection, project_id)?;
    if project.writing_format == WritingFormat::WebSerial {
        return assemble_body(connection, project_id);
    }
    let volumes = volume_service::list_volumes(connection, project_id)?;
    let chapters = chapter_service::list_chapters(connection, project_id)?;
    let sections = collect_sections_for_volumes(connection, &volumes, &chapters, true)?;
    if sections.is_empty() {
        return Err(AppError::Validation(
            "project has no chapters to export".to_string(),
        ));
    }
    Ok((project.name, sections))
}

pub fn assemble_body(
    connection: &Connection,
    project_id: &str,
) -> Result<(String, Vec<ExportSection>), AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let project = project_service::get_project(connection, project_id)?;
    let volumes = volume_service::list_volumes(connection, project_id)?;
    let chapters = chapter_service::list_chapters(connection, project_id)?;
    let body_volumes: Vec<_> = volumes
        .into_iter()
        .filter(|v| v.matter == VolumeMatter::Body)
        .collect();
    let body_chapters: Vec<_> = chapters
        .into_iter()
        .filter(|c| c.matter == VolumeMatter::Body)
        .collect();
    let sections = collect_sections_for_volumes(connection, &body_volumes, &body_chapters, true)?;
    if sections.is_empty() {
        return Err(AppError::Validation(
            "body has no chapters to export".to_string(),
        ));
    }
    Ok((project.name, sections))
}

pub fn assemble_volume(
    connection: &Connection,
    volume_id: &str,
) -> Result<(String, String, Vec<ExportSection>), AppError> {
    let volume = volume_service::get_volume(connection, volume_id)?;
    project_guard::require_existing_project(connection, &volume.project_id)?;
    let chapters = chapter_service::list_chapters(connection, &volume.project_id)?;
    let sections =
        collect_sections_for_volumes(connection, std::slice::from_ref(&volume), &chapters, false)?;
    if sections.is_empty() {
        return Err(AppError::Validation(
            "volume has no chapters to export".to_string(),
        ));
    }
    Ok((volume.project_id, volume.title, sections))
}

pub fn assemble_chapter(
    connection: &Connection,
    chapter_id: &str,
) -> Result<(String, Vec<ExportSection>), AppError> {
    let chapter = chapter_service::get_chapter(connection, chapter_id)?;
    project_guard::require_existing_project(connection, &chapter.project_id)?;
    Ok((
        chapter.project_id.clone(),
        vec![ExportSection {
            heading: chapter.title.clone(),
            body: chapter.content,
            depth: 0,
        }],
    ))
}

/// Build sections for the given volumes.
/// Book order: front → independent body + body volumes → back.
/// Within each volume, chapters follow outline tree order (DFS).
pub fn collect_sections_for_volumes(
    connection: &Connection,
    volumes: &[Volume],
    chapters: &[ChapterSummary],
    include_independent_body: bool,
) -> Result<Vec<ExportSection>, AppError> {
    let body_volume_count = volumes
        .iter()
        .filter(|v| v.matter == VolumeMatter::Body)
        .count();
    let mut sections = Vec::new();
    let mut independent_emitted = false;

    let mut push_independent = |sections: &mut Vec<ExportSection>| -> Result<(), AppError> {
        if !include_independent_body || independent_emitted {
            return Ok(());
        }
        independent_emitted = true;
        let independent: Vec<_> = chapters
            .iter()
            .filter(|c| c.volume_id.is_none() && c.matter == VolumeMatter::Body)
            .cloned()
            .collect();
        push_tree_sections(
            connection,
            &independent,
            None,
            &mut |title: &str, _depth: u8| title.to_string(),
            sections,
        )?;
        Ok(())
    };

    for volume in volumes {
        if volume.matter == VolumeMatter::Body {
            push_independent(&mut sections)?;
        }
        let volume_chapters: Vec<_> = chapters
            .iter()
            .filter(|c| c.volume_id.as_deref() == Some(volume.id.as_str()))
            .cloned()
            .collect();
        let prefix_volume = volume.matter == VolumeMatter::Body && body_volume_count > 1;
        let volume_title = volume.title.clone();
        let mut heading_for = |title: &str, depth: u8| {
            if prefix_volume && depth == 0 {
                format!("{} · {}", volume_title, title)
            } else {
                title.to_string()
            }
        };
        push_tree_sections(
            connection,
            &volume_chapters,
            None,
            &mut heading_for,
            &mut sections,
        )?;
    }

    push_independent(&mut sections)?;
    Ok(sections)
}

fn push_tree_sections(
    connection: &Connection,
    chapters: &[ChapterSummary],
    parent_id: Option<&str>,
    heading_for: &mut dyn FnMut(&str, u8) -> String,
    sections: &mut Vec<ExportSection>,
) -> Result<(), AppError> {
    let mut roots: Vec<&ChapterSummary> = chapters
        .iter()
        .filter(|c| match parent_id {
            None => {
                c.parent_id.is_none()
                    || !chapters
                        .iter()
                        .any(|p| Some(p.id.as_str()) == c.parent_id.as_deref())
            }
            Some(pid) => c.parent_id.as_deref() == Some(pid),
        })
        .collect();
    roots.sort_by_key(|c| c.sort_order);

    for chapter in roots {
        let depth = nesting_depth(chapters, chapter);
        let full = chapter_service::get_chapter(connection, &chapter.id)?;
        sections.push(ExportSection {
            heading: heading_for(&chapter.title, depth),
            body: full.content,
            depth,
        });
        push_tree_sections(
            connection,
            chapters,
            Some(chapter.id.as_str()),
            heading_for,
            sections,
        )?;
    }
    Ok(())
}

fn nesting_depth(chapters: &[ChapterSummary], chapter: &ChapterSummary) -> u8 {
    let mut depth = 0u8;
    let mut current = chapter.parent_id.as_deref();
    let mut guard = 0u8;
    while let Some(pid) = current {
        if guard > 32 {
            break;
        }
        guard += 1;
        let Some(parent) = chapters.iter().find(|c| c.id == pid) else {
            break;
        };
        depth = depth.saturating_add(1);
        current = parent.parent_id.as_deref();
    }
    depth
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory_migrated;
    use crate::models::{
        ChapterRole, CreateChapterInput, CreateProjectInput, CreateVolumeInput, ProjectStatus,
        VolumeMatter,
    };
    use crate::services::book_structure_service;

    #[test]
    fn collect_sections_orders_front_before_independent_body() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Order Demo".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        book_structure_service::ensure_book_sections(&conn, &project.id).unwrap();
        book_structure_service::create_matter_chapter(
            &conn,
            crate::models::CreateMatterChapterInput {
                project_id: project.id.clone(),
                role: ChapterRole::Toc,
                title: Some("目录".into()),
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: None,
                parent_id: None,
                title: "Independent Body".into(),
                role: None,
            },
        )
        .unwrap();

        let volumes = volume_service::list_volumes(&conn, &project.id).unwrap();
        let chapters = chapter_service::list_chapters(&conn, &project.id).unwrap();
        let sections = collect_sections_for_volumes(&conn, &volumes, &chapters, true).unwrap();
        assert!(sections.len() >= 2);
        assert_eq!(sections[0].heading, "目录");
        assert_eq!(sections[1].heading, "Independent Body");
        assert_eq!(
            volumes.iter().map(|v| v.matter).collect::<Vec<_>>(),
            vec![VolumeMatter::Front, VolumeMatter::Back]
        );
    }

    #[test]
    fn collect_sections_follows_outline_tree_order() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Tree".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "Vol".into(),
                description: None,
            },
        )
        .unwrap();
        let parent = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id.clone()),
                parent_id: None,
                title: "Parent".into(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id.clone()),
                parent_id: Some(parent.id.clone()),
                title: "Child".into(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Sibling".into(),
                role: None,
            },
        )
        .unwrap();

        let volumes = volume_service::list_volumes(&conn, &project.id).unwrap();
        let chapters = chapter_service::list_chapters(&conn, &project.id).unwrap();
        let sections = collect_sections_for_volumes(&conn, &volumes, &chapters, true).unwrap();
        let headings: Vec<_> = sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(headings, vec!["Parent", "Child", "Sibling"]);
        assert_eq!(sections[0].depth, 0);
        assert_eq!(sections[1].depth, 1);
        assert_eq!(sections[2].depth, 0);
    }

    #[test]
    fn export_project_orders_front_body_back() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Order Demo".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        book_structure_service::ensure_book_sections(&conn, &project.id).unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "Vol".into(),
                description: None,
            },
        )
        .unwrap();
        book_structure_service::create_matter_chapter(
            &conn,
            crate::models::CreateMatterChapterInput {
                project_id: project.id.clone(),
                role: ChapterRole::Toc,
                title: Some("Contents".into()),
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Body Chapter".into(),
                role: None,
            },
        )
        .unwrap();
        book_structure_service::create_matter_chapter(
            &conn,
            crate::models::CreateMatterChapterInput {
                project_id: project.id.clone(),
                role: ChapterRole::Afterword,
                title: Some("Epilogue".into()),
            },
        )
        .unwrap();

        let (name, sections) = assemble_project(&conn, &project.id).unwrap();
        assert_eq!(name, "Order Demo");
        let headings: Vec<_> = sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(headings, vec!["Contents", "Body Chapter", "Epilogue"]);
    }
}