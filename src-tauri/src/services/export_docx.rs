//! Export writing project / chapter bodies to a local Word (.docx) file.

use std::fs::File;
use std::path::{Path, PathBuf};

use docx_rs::{
    AlignmentType, Docx, LineSpacing, Paragraph, Pic, Run, RunFonts, SpecialIndentType,
};
use rusqlite::Connection;

use crate::error::AppError;
use crate::services::export_assemble::{self, ExportSection};
use crate::services::media_asset_service::{self, parse_media_uri};

/// First-line indent in twips (approx two Chinese characters at 12pt).
const FIRST_LINE_INDENT_TWIPS: i32 = 480;
/// Body line spacing (240 = single; 360 approx 1.5).
const BODY_LINE_SPACING: i32 = 360;
/// Preferred CJK-capable font name for Word (user machine resolves actual face).
const BODY_FONT: &str = "Microsoft YaHei";
/// Max embedded image width in EMUs (approx 5.5 inches).
const MAX_IMAGE_WIDTH_EMU: u32 = 5029200;

pub fn export_project_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (name, sections) = export_assemble::assemble_project(connection, project_id)?;
    write_docx(connection, project_id, &name, &sections, destination)
}

pub fn export_body_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (name, sections) = export_assemble::assemble_body(connection, project_id)?;
    write_docx(connection, project_id, &name, &sections, destination)
}

pub fn export_volume_to_path(
    connection: &Connection,
    volume_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (project_id, title, sections) = export_assemble::assemble_volume(connection, volume_id)?;
    write_docx(connection, &project_id, &title, &sections, destination)
}

pub fn export_chapter_to_path(
    connection: &Connection,
    chapter_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (project_id, sections) = export_assemble::assemble_chapter(connection, chapter_id)?;
    let title = sections
        .first()
        .map(|s| s.heading.as_str())
        .unwrap_or("Chapter");
    write_docx(connection, &project_id, title, &sections, destination)
}

fn write_docx(
    connection: &Connection,
    project_id: &str,
    doc_title: &str,
    sections: &[ExportSection],
    destination: &str,
) -> Result<(), AppError> {
    let path = PathBuf::from(destination);
    validate_destination(&path)?;

    let mut docx = Docx::new();
    docx = docx.add_paragraph(
        Paragraph::new()
            .align(AlignmentType::Center)
            .add_run(
                Run::new()
                    .add_text(sanitize_title(doc_title))
                    .size(36)
                    .bold()
                    .fonts(body_fonts()),
            ),
    );
    docx = docx.add_paragraph(Paragraph::new());

    for (index, section) in sections.iter().enumerate() {
        let heading_size = if section.depth == 0 { 28 } else { 24 };
        let mut heading = Paragraph::new().add_run(
            Run::new()
                .add_text(&section.heading)
                .size(heading_size)
                .bold()
                .fonts(body_fonts()),
        );
        if index > 0 {
            heading = heading.page_break_before(true);
        }
        if section.depth > 0 {
            let nest = i32::from(section.depth.min(3)) * 240;
            heading = heading.indent(Some(nest), None, None, None);
        }
        docx = docx.add_paragraph(heading);

        let body = plain_body(&section.body);
        for paragraph in body.split('\n') {
            if let Some(media_id) = parse_standalone_media_image(paragraph) {
                docx = append_media_paragraph(docx, connection, project_id, media_id);
                continue;
            }
            let trimmed = paragraph.trim_end();
            if trimmed.is_empty() {
                docx = docx.add_paragraph(Paragraph::new());
                continue;
            }
            docx = docx.add_paragraph(
                Paragraph::new()
                    .line_spacing(LineSpacing::new().line(BODY_LINE_SPACING))
                    .indent(
                        None,
                        Some(SpecialIndentType::FirstLine(FIRST_LINE_INDENT_TWIPS)),
                        None,
                        None,
                    )
                    .add_run(
                        Run::new()
                            .add_text(trimmed)
                            .size(22)
                            .fonts(body_fonts()),
                    ),
            );
        }
    }

    let file = File::create(&path).map_err(|e| {
        AppError::Io(format!("could not create Word file: {e}"))
    })?;
    docx.build()
        .pack(file)
        .map_err(|e| AppError::Io(format!("could not write Word file: {e}")))?;
    Ok(())
}

fn append_media_paragraph(
    docx: Docx,
    connection: &Connection,
    project_id: &str,
    media_id: &str,
) -> Docx {
    let Ok(Some((_mime, bytes))) =
        media_asset_service::get_media_bytes_for_project(connection, project_id, media_id)
    else {
        return docx.add_paragraph(
            Paragraph::new().add_run(
                Run::new()
                    .add_text("[image missing]")
                    .size(20)
                    .fonts(body_fonts()),
            ),
        );
    };

    let pic = match build_pic(&bytes) {
        Some(pic) => pic,
        None => {
            return docx.add_paragraph(
                Paragraph::new().add_run(
                    Run::new()
                        .add_text("[image undecodable]")
                        .size(20)
                        .fonts(body_fonts()),
                ),
            );
        }
    };

    docx.add_paragraph(Paragraph::new().add_run(Run::new().add_image(pic)))
}

fn build_pic(bytes: &[u8]) -> Option<Pic> {
    let mut pic = Pic::new(bytes);
    let (w, h) = pic.size;
    if w == 0 || h == 0 {
        return None;
    }
    if w > MAX_IMAGE_WIDTH_EMU {
        let scale = MAX_IMAGE_WIDTH_EMU as f64 / w as f64;
        let new_w = MAX_IMAGE_WIDTH_EMU;
        let new_h = ((h as f64) * scale).round() as u32;
        pic = pic.size(new_w, new_h.max(1));
    }
    Some(pic)
}

fn parse_standalone_media_image(paragraph: &str) -> Option<&str> {
    let trimmed = paragraph.trim();
    let rest = trimmed.strip_prefix("![")?;
    let close_alt = rest.find(']')?;
    let after_alt = &rest[close_alt + 1..];
    let url_part = after_alt.strip_prefix('(')?.strip_suffix(')')?;
    let url = url_part.split_whitespace().next()?.trim_matches('"');
    parse_media_uri(url)
}

fn body_fonts() -> RunFonts {
    RunFonts::new()
        .ascii(BODY_FONT)
        .hi_ansi(BODY_FONT)
        .east_asia(BODY_FONT)
}

fn plain_body(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            let mut s = line.trim_end().to_string();
            while s.starts_with('#') {
                s = s.trim_start_matches('#').trim_start().to_string();
            }
            s.replace("**", "")
                .replace("__", "")
                .replace('*', "")
                .replace('_', "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn sanitize_title(title: &str) -> String {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        "Virelai Export".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

fn validate_destination(path: &Path) -> Result<(), AppError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "docx" {
        return Err(AppError::Validation(
            "export destination must end with .docx".to_string(),
        ));
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(AppError::Validation(
                "export destination folder does not exist".to_string(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory_migrated;
    use crate::models::{
        CreateChapterInput, CreateProjectInput, CreateVolumeInput, ProjectStatus,
        SaveChapterContentInput,
    };
    use crate::services::{chapter_service, project_service, volume_service};
    use uuid::Uuid;

    #[test]
    fn export_project_writes_docx() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Docx Demo".into(),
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
        let chapter = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Chapter".into(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::save_chapter_content(
            &conn,
            SaveChapterContentInput {
                id: chapter.id,
                content: "Hello Word export.\nSecond paragraph.".into(),
            },
        )
        .unwrap();

        let path = std::env::temp_dir().join(format!("virelai-export-{}.docx", Uuid::new_v4()));
        export_project_to_path(&conn, &project.id, path.to_str().unwrap()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(&[0x50, 0x4b]));
        assert!(bytes.len() > 1000);
    }
}
