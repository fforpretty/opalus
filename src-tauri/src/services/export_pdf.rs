//! Export writing project / chapter bodies to a local PDF file.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use printpdf::{
    image_crate, BuiltinFont, Image, ImageTransform, Mm, PdfDocument, PdfDocumentReference,
};
use rusqlite::Connection;

use crate::error::AppError;
use crate::models::{ChapterSummary, Volume, VolumeMatter, WritingFormat};
use crate::services::media_asset_service::{self, parse_media_uri};
use crate::services::{chapter_service, project_guard, project_service, volume_service};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const MARGIN_MM: f32 = 18.0;
const USABLE_WIDTH_MM: f32 = PAGE_WIDTH_MM - MARGIN_MM * 2.0;
const TITLE_PT: f32 = 16.0;
const HEADING_PT: f32 = 13.0;
const BODY_PT: f32 = 11.0;
const LINE_MM: f32 = 6.0;
/// 1 PDF point in mm (1/72 inch).
const PT_TO_MM: f32 = 25.4 / 72.0;

#[derive(Debug, Clone)]
struct PdfSection {
    heading: String,
    body: String,
}

pub fn export_project_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let project = project_service::get_project(connection, project_id)?;
    // Web serial projects have no front/back publishing sections — project PDF is body-only.
    if project.writing_format == WritingFormat::WebSerial {
        return export_body_to_path(connection, project_id, destination);
    }
    let volumes = volume_service::list_volumes(connection, project_id)?;
    let chapters = chapter_service::list_chapters(connection, project_id)?;
    let sections = collect_sections_for_volumes(connection, &volumes, &chapters, true)?;
    if sections.is_empty() {
        return Err(AppError::Validation(
            "project has no chapters to export".to_string(),
        ));
    }
    write_pdf(
        connection,
        project_id,
        &project.name,
        &sections,
        destination,
    )
}

/// Export all body-matter chapters (independent + body volumes), excluding front/back.
pub fn export_body_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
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
    write_pdf(
        connection,
        project_id,
        &project.name,
        &sections,
        destination,
    )
}

pub fn export_volume_to_path(
    connection: &Connection,
    volume_id: &str,
    destination: &str,
) -> Result<(), AppError> {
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
    write_pdf(
        connection,
        &volume.project_id,
        &volume.title,
        &sections,
        destination,
    )
}

pub fn export_chapter_to_path(
    connection: &Connection,
    chapter_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let chapter = chapter_service::get_chapter(connection, chapter_id)?;
    project_guard::require_existing_project(connection, &chapter.project_id)?;
    write_pdf(
        connection,
        &chapter.project_id,
        &chapter.title,
        &[PdfSection {
            heading: chapter.title.clone(),
            body: chapter.content,
        }],
        destination,
    )
}

/// Build PDF sections for the given volumes.
/// Book order: front → independent body + body volumes → back.
/// Independent body chapters are emitted once, immediately before the first body volume
/// (or after front / before back when there is no body volume).
fn collect_sections_for_volumes(
    connection: &Connection,
    volumes: &[Volume],
    chapters: &[ChapterSummary],
    include_independent_body: bool,
) -> Result<Vec<PdfSection>, AppError> {
    let body_volume_count = volumes
        .iter()
        .filter(|v| v.matter == VolumeMatter::Body)
        .count();
    let mut sections = Vec::new();
    let mut independent_emitted = false;

    let mut push_independent = |sections: &mut Vec<PdfSection>| -> Result<(), AppError> {
        if !include_independent_body || independent_emitted {
            return Ok(());
        }
        independent_emitted = true;
        let mut independent: Vec<_> = chapters
            .iter()
            .filter(|c| c.volume_id.is_none() && c.matter == VolumeMatter::Body)
            .collect();
        independent.sort_by_key(|c| c.sort_order);
        for chapter in independent {
            let full = chapter_service::get_chapter(connection, &chapter.id)?;
            sections.push(PdfSection {
                heading: chapter.title.clone(),
                body: full.content,
            });
        }
        Ok(())
    };

    for volume in volumes {
        if volume.matter == VolumeMatter::Body {
            push_independent(&mut sections)?;
        }
        let mut volume_chapters: Vec<_> = chapters
            .iter()
            .filter(|c| c.volume_id.as_deref() == Some(volume.id.as_str()))
            .collect();
        volume_chapters.sort_by_key(|c| c.sort_order);
        for chapter in volume_chapters {
            let full = chapter_service::get_chapter(connection, &chapter.id)?;
            let heading = if volume.matter == VolumeMatter::Body && body_volume_count > 1 {
                format!("{} · {}", volume.title, chapter.title)
            } else {
                chapter.title.clone()
            };
            sections.push(PdfSection {
                heading,
                body: full.content,
            });
        }
    }

    // Body-only export with no body volumes, or front/back-only volume lists:
    // still emit independent chapters if requested.
    push_independent(&mut sections)?;

    Ok(sections)
}

fn write_pdf(
    connection: &Connection,
    project_id: &str,
    doc_title: &str,
    sections: &[PdfSection],
    destination: &str,
) -> Result<(), AppError> {
    let path = PathBuf::from(destination);
    validate_destination(&path)?;

    let (doc, page_id, layer_id) = PdfDocument::new(
        sanitize_pdf_title(doc_title),
        Mm(PAGE_WIDTH_MM),
        Mm(PAGE_HEIGHT_MM),
        "Layer 1",
    );
    let font = add_body_font(&doc)?;

    let mut page = page_id;
    let mut layer = layer_id;
    let mut cursor_y = PAGE_HEIGHT_MM - MARGIN_MM;

    let title_max = max_units_for_pt(TITLE_PT);
    let heading_max = max_units_for_pt(HEADING_PT);
    let body_max = max_units_for_pt(BODY_PT);

    for line in wrap_line(doc_title, title_max) {
        ensure_space(&doc, &mut page, &mut layer, &mut cursor_y, LINE_MM * 1.4);
        let layer_ref = doc.get_page(page).get_layer(layer);
        layer_ref.use_text(line, TITLE_PT, Mm(MARGIN_MM), Mm(cursor_y), &font);
        cursor_y -= LINE_MM * 1.4;
    }
    cursor_y -= LINE_MM * 0.6;

    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            cursor_y -= LINE_MM * 0.8;
        }
        for line in wrap_line(&section.heading, heading_max) {
            ensure_space(&doc, &mut page, &mut layer, &mut cursor_y, LINE_MM * 1.2);
            let layer_ref = doc.get_page(page).get_layer(layer);
            layer_ref.use_text(line, HEADING_PT, Mm(MARGIN_MM), Mm(cursor_y), &font);
            cursor_y -= LINE_MM * 1.2;
        }

        let body = plain_body(&section.body);
        for paragraph in body.split('\n') {
            if let Some(media_id) = parse_standalone_media_image(paragraph) {
                draw_media_image(
                    connection,
                    project_id,
                    media_id,
                    &doc,
                    &mut page,
                    &mut layer,
                    &mut cursor_y,
                    &font,
                );
                continue;
            }
            let lines = if paragraph.trim().is_empty() {
                vec![String::new()]
            } else {
                wrap_line(paragraph, body_max)
            };
            for line in lines {
                ensure_space(&doc, &mut page, &mut layer, &mut cursor_y, LINE_MM);
                if !line.is_empty() {
                    let layer_ref = doc.get_page(page).get_layer(layer);
                    layer_ref.use_text(line, BODY_PT, Mm(MARGIN_MM), Mm(cursor_y), &font);
                }
                cursor_y -= LINE_MM;
            }
        }
    }

    let file = File::create(&path).map_err(|e| {
        AppError::Io(format!("could not create PDF file: {e}"))
    })?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| AppError::Io(format!("could not write PDF file: {e}")))?;
    Ok(())
}

/// Match a paragraph that is only `![alt](virelai-media://uuid)` (optional title).
fn parse_standalone_media_image(paragraph: &str) -> Option<&str> {
    let trimmed = paragraph.trim();
    let rest = trimmed.strip_prefix("![")?;
    let close_alt = rest.find(']')?;
    let after_alt = &rest[close_alt + 1..];
    let url_part = after_alt.strip_prefix('(')?.strip_suffix(')')?;
    let url = url_part.split_whitespace().next()?.trim_matches('"');
    parse_media_uri(url)
}

fn draw_media_image(
    connection: &Connection,
    project_id: &str,
    media_id: &str,
    doc: &PdfDocumentReference,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    font: &printpdf::IndirectFontRef,
) {
    let Ok(Some((_mime, bytes))) =
        media_asset_service::get_media_bytes_for_project(connection, project_id, media_id)
    else {
        place_placeholder(
            doc,
            page,
            layer,
            cursor_y,
            font,
            "[image missing]",
        );
        return;
    };
    let Ok(dynamic) = image_crate::load_from_memory(&bytes) else {
        place_placeholder(doc, page, layer, cursor_y, font, "[image undecodable]");
        return;
    };
    let image = Image::from_dynamic_image(&dynamic);
    let dpi = 150.0_f32;
    let px_w = image.image.width.0 as f32;
    let px_h = image.image.height.0 as f32;
    if px_w <= 0.0 || px_h <= 0.0 {
        place_placeholder(doc, page, layer, cursor_y, font, "[image empty]");
        return;
    }
    let width_mm = px_w / dpi * 25.4;
    let height_mm = px_h / dpi * 25.4;
    let scale = (USABLE_WIDTH_MM / width_mm).min(1.0);
    let draw_w = width_mm * scale;
    let draw_h = height_mm * scale;
    let need = draw_h + LINE_MM;
    ensure_space(doc, page, layer, cursor_y, need);
    let bottom = (*cursor_y - draw_h).max(MARGIN_MM);
    let layer_ref = doc.get_page(*page).get_layer(*layer);
    image.add_to_layer(
        layer_ref,
        ImageTransform {
            translate_x: Some(Mm(MARGIN_MM)),
            translate_y: Some(Mm(bottom)),
            scale_x: Some(scale),
            scale_y: Some(scale),
            dpi: Some(dpi),
            ..Default::default()
        },
    );
    *cursor_y = bottom - LINE_MM * 0.4;
    let _ = draw_w;
}

fn place_placeholder(
    doc: &PdfDocumentReference,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    font: &printpdf::IndirectFontRef,
    text: &str,
) {
    ensure_space(doc, page, layer, cursor_y, LINE_MM);
    let layer_ref = doc.get_page(*page).get_layer(*layer);
    layer_ref.use_text(text, BODY_PT, Mm(MARGIN_MM), Mm(*cursor_y), font);
    *cursor_y -= LINE_MM;
}

fn ensure_space(
    doc: &PdfDocumentReference,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    need_mm: f32,
) {
    if *cursor_y - need_mm >= MARGIN_MM {
        return;
    }
    let (next_page, next_layer) = doc.add_page(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), "Layer 1");
    *page = next_page;
    *layer = next_layer;
    *cursor_y = PAGE_HEIGHT_MM - MARGIN_MM;
}

fn add_body_font(
    doc: &PdfDocumentReference,
) -> Result<printpdf::IndirectFontRef, AppError> {
    for candidate in windows_font_candidates() {
        if !candidate.exists() {
            continue;
        }
        let Ok(file) = File::open(&candidate) else {
            continue;
        };
        if let Ok(font) = doc.add_external_font(file) {
            return Ok(font);
        }
    }
    doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| {
        AppError::Internal(format!("could not load PDF builtin font: {e}"))
    })
}

fn windows_font_candidates() -> Vec<PathBuf> {
    let windir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let fonts = windir.join("Fonts");
    [
        "msyh.ttf",
        "msyhbd.ttf",
        "simhei.ttf",
        "simfang.ttf",
        "simkai.ttf",
        "arialuni.ttf",
        "NotoSansSC-Regular.otf",
        "arial.ttf",
    ]
    .into_iter()
    .map(|name| fonts.join(name))
    .collect()
}

fn validate_destination(path: &Path) -> Result<(), AppError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "pdf" {
        return Err(AppError::Validation(
            "export destination must end with .pdf".to_string(),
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

fn sanitize_pdf_title(title: &str) -> String {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        "Virelai Export".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

/// Light Markdown → plain lines for PDF body (keep readable prose).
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

/// Approximate wrap budget for `pt` size: ASCII ≈ 1 unit, CJK ≈ 2 units ≈ 1 em.
fn max_units_for_pt(pt: f32) -> usize {
    let em_mm = pt * PT_TO_MM;
    let unit_mm = em_mm / 2.0;
    if unit_mm <= 0.0 {
        return 8;
    }
    ((USABLE_WIDTH_MM / unit_mm).floor() as usize).max(8)
}

fn wrap_line(text: &str, max_units: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut units = 0usize;
    for ch in text.chars() {
        let w = if ch.is_ascii() { 1 } else { 2 };
        if units + w > max_units && !current.is_empty() {
            lines.push(current);
            current = String::new();
            units = 0;
        }
        current.push(ch);
        units += w;
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory_migrated;
    use crate::models::{
        CreateChapterInput, CreateProjectInput, CreateVolumeInput, ProjectStatus,
        SaveChapterContentInput,
    };
    use uuid::Uuid;

    #[test]
    fn wrap_mixed_width() {
        let lines = wrap_line("ab你好cd", 4);
        assert!(lines.len() >= 2);
    }

    #[test]
    fn parse_standalone_media_image_accepts_markdown() {
        let id = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
        assert_eq!(
            parse_standalone_media_image(&format!("![alt](virelai-media://{id})")),
            Some(id)
        );
        assert_eq!(
            parse_standalone_media_image(&format!("![x](virelai-media://{id} \"title\")")),
            Some(id)
        );
        assert_eq!(parse_standalone_media_image("plain text"), None);
        assert_eq!(
            parse_standalone_media_image("![a](https://example.com/x.png)"),
            None
        );
    }

    #[test]
    fn export_project_embeds_virelai_media_image() {
        use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
        // 1×1 PNG
        const PNG: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x00, 0x03, 0x00, 0x01, 0x00, 0x05, 0xfe,
            0xd4, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Media PDF".into(),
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
                title: "Illustrated".into(),
                role: None,
            },
        )
        .unwrap();
        let asset = media_asset_service::import_media_asset(
            &conn,
            &project.id,
            &BASE64.encode(PNG),
            "image/png",
        )
        .unwrap();
        let body = format!("Before.\n\n![fig](virelai-media://{})\n\nAfter.", asset.id);
        chapter_service::save_chapter_content(
            &conn,
            SaveChapterContentInput {
                id: chapter.id,
                content: body,
            },
        )
        .unwrap();

        let path = std::env::temp_dir().join(format!("virelai-media-export-{}.pdf", Uuid::new_v4()));
        export_project_to_path(&conn, &project.id, path.to_str().unwrap()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"%PDF"));
        // Embedded image streams are much larger than text-only PDFs from this fixture.
        assert!(
            bytes.len() > 800,
            "expected embedded image to enlarge PDF, got {}",
            bytes.len()
        );
    }

    #[test]
    fn body_wrap_uses_page_width() {
        // A4 usable width at 11pt should allow ~80+ half-em units, not the old hard-coded 42.
        assert!(max_units_for_pt(BODY_PT) >= 80);
        let latin: String = "a".repeat(70);
        let lines = wrap_line(&latin, max_units_for_pt(BODY_PT));
        assert_eq!(lines.len(), 1, "70 ASCII chars should fit on one body line");
    }

    #[test]
    fn collect_sections_orders_front_before_independent_body() {
        use crate::models::{ChapterRole, VolumeMatter};
        use crate::services::book_structure_service;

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
        let sections =
            collect_sections_for_volumes(&conn, &volumes, &chapters, true).unwrap();
        assert!(sections.len() >= 2);
        assert_eq!(sections[0].heading, "目录");
        assert_eq!(sections[1].heading, "Independent Body");
        assert_eq!(
            volumes.iter().map(|v| v.matter).collect::<Vec<_>>(),
            vec![VolumeMatter::Front, VolumeMatter::Back]
        );
    }

    #[test]
    fn export_project_writes_pdf() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "PDF Demo".into(),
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
                title: "卷一".into(),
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
                title: "开篇".into(),
                role: None,
            },
        )
        .unwrap();
        chapter_service::save_chapter_content(
            &conn,
            SaveChapterContentInput {
                id: chapter.id,
                content: "第一行。\n第二行。".into(),
            },
        )
        .unwrap();

        let path = std::env::temp_dir().join(format!("virelai-export-{}.pdf", Uuid::new_v4()));
        export_project_to_path(&conn, &project.id, path.to_str().unwrap()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 200);
    }

    #[test]
    fn export_project_for_web_serial_is_body_only() {
        use crate::models::WritingFormat;
        use crate::services::book_structure_service;

        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Serial Export".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: Some(WritingFormat::WebSerial),
            },
        )
        .unwrap();
        assert!(book_structure_service::ensure_book_sections(&conn, &project.id).is_err());

        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "Arc 1".into(),
                description: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "Episode 1".into(),
                role: None,
            },
        )
        .unwrap();

        let dir = std::env::temp_dir().join(format!("virelai-serial-export-{}.pdf", Uuid::new_v4()));
        export_project_to_path(&conn, &project.id, dir.to_str().unwrap()).expect("export");
        let bytes = std::fs::read(&dir).expect("read pdf");
        let _ = std::fs::remove_file(&dir);
        assert!(bytes.starts_with(b"%PDF"));
    }

    #[test]
    fn export_project_orders_front_body_back() {
        use crate::models::{ChapterRole, VolumeMatter};
        use crate::services::book_structure_service;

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

        let volumes = volume_service::list_volumes(&conn, &project.id).unwrap();
        assert_eq!(volumes[0].matter, VolumeMatter::Front);
        assert!(volumes.iter().any(|v| v.matter == VolumeMatter::Body));
        assert_eq!(volumes.last().unwrap().matter, VolumeMatter::Back);

        let chapters = chapter_service::list_chapters(&conn, &project.id).unwrap();
        let matters: Vec<_> = chapters.iter().map(|c| c.matter).collect();
        assert!(matters.contains(&VolumeMatter::Front));
        assert!(matters.contains(&VolumeMatter::Body));
        assert!(matters.contains(&VolumeMatter::Back));
        // Summaries are ordered front → body → back.
        let first_front = chapters.iter().position(|c| c.matter == VolumeMatter::Front);
        let first_body = chapters.iter().position(|c| c.matter == VolumeMatter::Body);
        let first_back = chapters.iter().position(|c| c.matter == VolumeMatter::Back);
        assert!(first_front < first_body);
        assert!(first_body < first_back);

        let sections = collect_sections_for_volumes(&conn, &volumes, &chapters, true).unwrap();
        let headings: Vec<_> = sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(
            headings,
            vec!["Contents", "Body Chapter", "Epilogue"]
        );
    }
}
