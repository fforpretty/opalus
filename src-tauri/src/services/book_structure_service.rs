//! Book anatomy helpers: ensure front/back sections, generate TOC.

use rusqlite::Connection;
use serde::Serialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    Chapter, ChapterRole, ChapterStatus, ChapterSummary, CreateMatterChapterInput, Volume,
    VolumeMatter, WritingFormat,
};
use crate::repositories::{chapter_repository, volume_repository};
use crate::services::{project_guard, project_service};
use crate::time_util::utc_now_iso;

fn require_book_writing_format(connection: &Connection, project_id: &str) -> Result<(), AppError> {
    let project = project_service::get_project(connection, project_id)?;
    if project.writing_format != WritingFormat::Book {
        return Err(AppError::Validation(
            "front/back matter is only available for book projects".to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct BookSections {
    pub front_volume: Volume,
    pub back_volume: Volume,
    /// Always false: title/copyright/TOC are opt-in via the outline menu (not auto-seeded).
    pub seeded_defaults: bool,
}

/// Ensure front/back section volumes exist.
///
/// Does **not** create title page / copyright / TOC chapters — those are optional
/// and can be added (or deleted) from the writing outline without being reseeded.
pub fn ensure_book_sections(
    connection: &Connection,
    project_id: &str,
) -> Result<BookSections, AppError> {
    project_guard::require_writable_project(connection, project_id)?;
    require_book_writing_format(connection, project_id)?;

    let tx = connection.unchecked_transaction()?;
    let front = ensure_section_volume(&tx, project_id, VolumeMatter::Front, "Front Matter")?;
    let back = ensure_section_volume(&tx, project_id, VolumeMatter::Back, "Back Matter")?;
    tx.commit()?;

    Ok(BookSections {
        front_volume: front,
        back_volume: back,
        seeded_defaults: false,
    })
}

pub fn create_matter_chapter(
    connection: &Connection,
    input: CreateMatterChapterInput,
) -> Result<ChapterSummary, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    require_book_writing_format(connection, &input.project_id)?;
    let matter = input.role.allowed_matter();
    let sections = ensure_book_sections(connection, &input.project_id)?;
    let volume = match matter {
        VolumeMatter::Front => sections.front_volume,
        VolumeMatter::Back => sections.back_volume,
        VolumeMatter::Body => {
            return Err(AppError::Validation(
                "matter chapters cannot target body".to_string(),
            ));
        }
    };

    // Unique roles (except appendix) — one per project.
    if input.role != ChapterRole::Appendix {
        if let Some(existing) =
            chapter_repository::find_by_role(connection, &input.project_id, input.role)?
        {
            return Err(AppError::Validation(format!(
                "chapter role already exists: {} ({})",
                input.role.as_str(),
                existing.id
            )));
        }
    }

    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .unwrap_or_else(|| input.role.default_title().to_string());

    let initial_content = if input.role == ChapterRole::Toc {
        generate_toc_markdown(connection, &input.project_id)?
    } else {
        String::new()
    };

    let tx = connection.unchecked_transaction()?;
    let summary = insert_matter_chapter(
        &tx,
        &input.project_id,
        &volume.id,
        input.role,
        Some(title),
        initial_content,
    )?;
    tx.commit()?;
    Ok(summary)
}

/// Rebuild TOC chapter content from the current body outline.
pub fn regenerate_toc(
    connection: &Connection,
    project_id: &str,
) -> Result<ChapterSummary, AppError> {
    project_guard::require_writable_project(connection, project_id)?;
    require_book_writing_format(connection, project_id)?;
    ensure_book_sections(connection, project_id)?;

    let toc = chapter_repository::find_by_role(connection, project_id, ChapterRole::Toc)?
        .ok_or_else(|| AppError::NotFound("toc chapter not found".to_string()))?;

    let markdown = generate_toc_markdown(connection, project_id)?;
    let word_count = chapter_repository::unicode_char_count(&markdown);
    let updated_at = utc_now_iso();
    let tx = connection.unchecked_transaction()?;
    chapter_repository::update_content(&tx, &toc.id, &markdown, word_count, &updated_at)?;
    tx.commit()?;

    let chapter = chapter_repository::get_by_id(connection, &toc.id)?
        .ok_or_else(|| AppError::NotFound(format!("chapter not found: {}", toc.id)))?;
    Ok(chapter.into_summary(VolumeMatter::Front))
}

/// Markdown outline of body volumes and chapters (front/back excluded).
pub fn generate_toc_markdown(
    connection: &Connection,
    project_id: &str,
) -> Result<String, AppError> {
    let volumes = volume_repository::list_by_project_matter(
        connection,
        project_id,
        VolumeMatter::Body,
    )?;
    let chapters = chapter_repository::list_summaries_by_project(connection, project_id)?;
    let body_chapters: Vec<_> = chapters
        .into_iter()
        .filter(|c| c.matter == VolumeMatter::Body)
        .collect();

    // No fixed-language heading — the TOC chapter title is localized in the UI.
    let mut lines = Vec::new();

    // Independent body chapters (no volume) first — common for new drafts.
    let independent_roots: Vec<_> = body_chapters
        .iter()
        .filter(|c| c.volume_id.is_none() && c.parent_id.is_none())
        .collect();
    if !independent_roots.is_empty() {
        for root in &independent_roots {
            append_toc_chapter(&mut lines, &body_chapters, root, 0);
        }
        lines.push(String::new());
    }

    // Volume headings when more than one body volume, or when mixing with
    // independent chapters (so volume groups stay distinguishable).
    let show_volume_headings = volumes.len() > 1
        || (!independent_roots.is_empty() && !volumes.is_empty());
    for volume in &volumes {
        if show_volume_headings {
            lines.push(format!("## {}", volume.title));
            lines.push(String::new());
        }
        let roots: Vec<_> = body_chapters
            .iter()
            .filter(|c| c.volume_id.as_deref() == Some(volume.id.as_str()) && c.parent_id.is_none())
            .collect();
        if roots.is_empty() {
            continue;
        }
        for root in roots {
            append_toc_chapter(&mut lines, &body_chapters, root, 0);
        }
        lines.push(String::new());
    }

    // Trim trailing blank lines.
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    Ok(lines.join("\n"))
}

fn append_toc_chapter(
    lines: &mut Vec<String>,
    all: &[ChapterSummary],
    chapter: &ChapterSummary,
    depth: usize,
) {
    let indent = "  ".repeat(depth);
    lines.push(format!("{indent}- {}", chapter.title));
    let children: Vec<_> = all
        .iter()
        .filter(|c| c.parent_id.as_deref() == Some(chapter.id.as_str()))
        .collect();
    for child in children {
        append_toc_chapter(lines, all, child, depth + 1);
    }
}

fn ensure_section_volume(
    connection: &Connection,
    project_id: &str,
    matter: VolumeMatter,
    title: &str,
) -> Result<Volume, AppError> {
    if let Some(existing) =
        volume_repository::get_section_volume(connection, project_id, matter)?
    {
        return Ok(existing);
    }
    let now = utc_now_iso();
    let sort_order =
        volume_repository::next_sort_order_for_matter(connection, project_id, matter)?;
    let volume = Volume {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        title: title.to_string(),
        description: String::new(),
        matter,
        sort_order,
        created_at: now.clone(),
        updated_at: now,
    };
    volume_repository::insert(connection, &volume)?;
    Ok(volume)
}

fn insert_matter_chapter(
    connection: &Connection,
    project_id: &str,
    volume_id: &str,
    role: ChapterRole,
    title: Option<String>,
    content: String,
) -> Result<ChapterSummary, AppError> {
    let now = utc_now_iso();
    let sort_order = chapter_repository::next_sort_order(connection, Some(volume_id), None)?;
    let word_count = chapter_repository::unicode_char_count(&content);
    let chapter = Chapter {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        volume_id: Some(volume_id.to_string()),
        parent_id: None,
        title: title.unwrap_or_else(|| role.default_title().to_string()),
        content,
        sort_order,
        status: ChapterStatus::Draft,
        role: Some(role),
        word_count,
        created_at: now.clone(),
        updated_at: now,
    };
    chapter_repository::insert(connection, &chapter)?;
    Ok(chapter.into_summary(role.allowed_matter()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::{
        CreateChapterInput, CreateMatterChapterInput, CreateProjectInput, CreateVolumeInput,
        ProjectStatus,
    };
    use crate::services::{chapter_service, project_service, volume_service};

    fn setup() -> Connection {
        db::open_memory_migrated().expect("migrated db")
    }

    fn seed_project(connection: &Connection) -> String {
        project_service::create_project(
            connection,
            CreateProjectInput {
                name: "Skybridge".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project")
        .id
    }

    #[test]
    fn web_serial_rejects_ensure_and_matter_chapter() {
        let conn = setup();
        let project_id = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Serial Only".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: Some(crate::models::WritingFormat::WebSerial),
            },
        )
        .expect("project")
        .id;

        let ensure_err = ensure_book_sections(&conn, &project_id).expect_err("ensure");
        assert!(matches!(ensure_err, AppError::Validation(_)));

        let matter_err = create_matter_chapter(
            &conn,
            CreateMatterChapterInput {
                project_id: project_id.clone(),
                role: ChapterRole::TitlePage,
                title: None,
            },
        )
        .expect_err("matter");
        assert!(matches!(matter_err, AppError::Validation(_)));

        let volumes = volume_repository::list_by_project(&conn, &project_id).expect("volumes");
        assert!(volumes.is_empty() || volumes.iter().all(|v| v.matter == VolumeMatter::Body));
        assert!(!volumes.iter().any(|v| v.matter == VolumeMatter::Front));
        assert!(!volumes.iter().any(|v| v.matter == VolumeMatter::Back));
    }

    #[test]
    fn ensure_creates_front_back_without_default_pages() {
        let conn = setup();
        let project_id = seed_project(&conn);
        let first = ensure_book_sections(&conn, &project_id).expect("ensure");
        assert_eq!(first.front_volume.matter, VolumeMatter::Front);
        assert_eq!(first.back_volume.matter, VolumeMatter::Back);
        assert!(!first.seeded_defaults);

        let chapters = chapter_repository::list_summaries_by_project(&conn, &project_id).unwrap();
        assert!(chapters.iter().all(|c| c.role.is_none() || c.matter == VolumeMatter::Body));
        assert!(!chapters.iter().any(|c| c.role == Some(ChapterRole::TitlePage)));
        assert!(!chapters.iter().any(|c| c.role == Some(ChapterRole::Copyright)));
        assert!(!chapters.iter().any(|c| c.role == Some(ChapterRole::Toc)));

        let second = ensure_book_sections(&conn, &project_id).expect("ensure again");
        assert!(!second.seeded_defaults);
        assert_eq!(first.front_volume.id, second.front_volume.id);
    }

    #[test]
    fn deleted_front_pages_are_not_reseeded_on_ensure() {
        let conn = setup();
        let project_id = seed_project(&conn);
        ensure_book_sections(&conn, &project_id).unwrap();
        create_matter_chapter(
            &conn,
            CreateMatterChapterInput {
                project_id: project_id.clone(),
                role: ChapterRole::Copyright,
                title: None,
            },
        )
        .unwrap();
        let chapters = chapter_repository::list_summaries_by_project(&conn, &project_id).unwrap();
        let copyright = chapters
            .iter()
            .find(|c| c.role == Some(ChapterRole::Copyright))
            .expect("copyright");
        chapter_service::delete_chapter(&conn, &copyright.id).expect("delete");

        ensure_book_sections(&conn, &project_id).unwrap();
        let after = chapter_repository::list_summaries_by_project(&conn, &project_id).unwrap();
        assert!(!after.iter().any(|c| c.role == Some(ChapterRole::Copyright)));
    }

    #[test]
    fn toc_generator_includes_nested_body_skips_front() {
        let conn = setup();
        let project_id = seed_project(&conn);
        ensure_book_sections(&conn, &project_id).unwrap();

        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project_id.clone(),
                title: "Book I".to_string(),
                description: None,
            },
        )
        .unwrap();
        let root = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: Some(volume.id.clone()),
                parent_id: None,
                title: "Chapter One".to_string(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: Some(volume.id.clone()),
                parent_id: Some(root.id.clone()),
                title: "Scene A".to_string(),
                role: None,
            },
        )
        .unwrap();

        let md = generate_toc_markdown(&conn, &project_id).unwrap();
        assert!(md.contains("Chapter One"));
        assert!(md.contains("Scene A"));
        assert!(!md.contains("Title Page"));
        assert!(!md.contains("Copyright"));
    }

    #[test]
    fn toc_generator_includes_independent_chapters_without_volumes() {
        let conn = setup();
        let project_id = seed_project(&conn);
        ensure_book_sections(&conn, &project_id).unwrap();

        let root = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: None,
                parent_id: None,
                title: "独立第一章".to_string(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: None,
                parent_id: Some(root.id),
                title: "小节".to_string(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: None,
                parent_id: None,
                title: "独立第二章".to_string(),
                role: None,
            },
        )
        .unwrap();

        let md = generate_toc_markdown(&conn, &project_id).unwrap();
        assert!(md.contains("- 独立第一章"), "{md}");
        assert!(md.contains("小节"), "{md}");
        assert!(md.contains("- 独立第二章"), "{md}");
        assert!(!md.contains("## "), "no volume headings when volumes empty: {md}");
    }

    #[test]
    fn body_chapter_rejects_publishing_role() {
        let conn = setup();
        let project_id = seed_project(&conn);
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project_id.clone(),
                title: "Vol".to_string(),
                description: None,
            },
        )
        .unwrap();
        let err = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id,
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Bad".to_string(),
                role: Some(ChapterRole::Preface),
            },
        )
        .expect_err("body + role must fail");
        assert!(
            format!("{err:?}").contains("body chapters cannot have a publishing role")
                || format!("{err:?}").contains("Validation")
        );
    }

    #[test]
    fn regenerate_toc_overwrites_content() {
        let conn = setup();
        let project_id = seed_project(&conn);
        ensure_book_sections(&conn, &project_id).unwrap();
        create_matter_chapter(
            &conn,
            CreateMatterChapterInput {
                project_id: project_id.clone(),
                role: ChapterRole::Toc,
                title: None,
            },
        )
        .unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project_id.clone(),
                title: "Vol".to_string(),
                description: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project_id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Only Chapter".to_string(),
                role: None,
            },
        )
        .unwrap();

        let summary = regenerate_toc(&conn, &project_id).unwrap();
        assert_eq!(summary.role, Some(ChapterRole::Toc));
        let full = chapter_repository::get_by_id(&conn, &summary.id).unwrap().unwrap();
        assert!(full.content.contains("Only Chapter"));
    }
}
