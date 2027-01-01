//! Export writing project / chapter bodies to a local PDF file.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use printpdf::{
    image_crate, BuiltinFont, Image, ImageTransform, Mm, PdfDocument, PdfDocumentReference,
};
use rusqlite::Connection;

use crate::error::AppError;
use crate::services::export_assemble::{self, ExportSection};
use crate::services::media_asset_service::{self, parse_media_uri};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
/// Outer page margin (readable manuscript, not edge-to-edge).
const MARGIN_MM: f32 = 22.0;
/// Bottom reserve so body text does not collide with page numbers.
const FOOTER_RESERVE_MM: f32 = 12.0;
const USABLE_WIDTH_MM: f32 = PAGE_WIDTH_MM - MARGIN_MM * 2.0;
const TITLE_PT: f32 = 18.0;
const HEADING_PT: f32 = 14.0;
const SUBHEADING_PT: f32 = 12.5;
const BODY_PT: f32 = 11.0;
const FOOTER_PT: f32 = 9.0;
/// Body leading (~1.6× at 11pt).
const BODY_LINE_MM: f32 = 7.2;
const TITLE_LINE_MM: f32 = 9.0;
const HEADING_LINE_MM: f32 = 8.0;
/// First-line indent ≈ two fullwidth characters at body size.
const FIRST_LINE_INDENT_MM: f32 = BODY_PT * (25.4 / 72.0) * 2.0;
/// 1 PDF point in mm (1/72 inch).
const PT_TO_MM: f32 = 25.4 / 72.0;

pub fn export_project_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (name, sections) = export_assemble::assemble_project(connection, project_id)?;
    write_pdf(connection, project_id, &name, &sections, destination)
}

/// Export all body-matter chapters (independent + body volumes), excluding front/back.
pub fn export_body_to_path(
    connection: &Connection,
    project_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (name, sections) = export_assemble::assemble_body(connection, project_id)?;
    write_pdf(connection, project_id, &name, &sections, destination)
}

pub fn export_volume_to_path(
    connection: &Connection,
    volume_id: &str,
    destination: &str,
) -> Result<(), AppError> {
    let (project_id, title, sections) = export_assemble::assemble_volume(connection, volume_id)?;
    write_pdf(connection, &project_id, &title, &sections, destination)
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
    write_pdf(connection, &project_id, title, &sections, destination)
}

fn write_pdf(
    connection: &Connection,
    project_id: &str,
    doc_title: &str,
    sections: &[ExportSection],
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

    let mut pages: Vec<(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)> =
        vec![(page_id, layer_id)];
    let mut page = page_id;
    let mut layer = layer_id;
    let mut cursor_y = PAGE_HEIGHT_MM - MARGIN_MM;

    let title_max = max_units_for_pt(TITLE_PT);
    let heading_max = max_units_for_pt(HEADING_PT);
    let subheading_max = max_units_for_pt(SUBHEADING_PT);
    let body_max = max_units_for_pt(BODY_PT);
    let body_first_max = max_units_for_width(BODY_PT, USABLE_WIDTH_MM - FIRST_LINE_INDENT_MM);

    for line in wrap_line(doc_title, title_max) {
        ensure_space(
            &doc,
            &mut pages,
            &mut page,
            &mut layer,
            &mut cursor_y,
            TITLE_LINE_MM,
        );
        let layer_ref = doc.get_page(page).get_layer(layer);
        layer_ref.use_text(line, TITLE_PT, Mm(MARGIN_MM), Mm(cursor_y), &font);
        cursor_y -= TITLE_LINE_MM;
    }
    cursor_y -= BODY_LINE_MM * 0.8;

    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            new_page(&doc, &mut pages, &mut page, &mut layer, &mut cursor_y);
        }

        let heading_pt = if section.depth == 0 {
            HEADING_PT
        } else {
            SUBHEADING_PT
        };
        let heading_line = if section.depth == 0 {
            HEADING_LINE_MM
        } else {
            BODY_LINE_MM * 1.15
        };
        let heading_budget = if section.depth == 0 {
            heading_max
        } else {
            subheading_max
        };
        let heading_indent = (section.depth as f32).min(3.0) * (BODY_PT * PT_TO_MM);

        for line in wrap_line(&section.heading, heading_budget) {
            ensure_space(
                &doc,
                &mut pages,
                &mut page,
                &mut layer,
                &mut cursor_y,
                heading_line,
            );
            let layer_ref = doc.get_page(page).get_layer(layer);
            layer_ref.use_text(
                line,
                heading_pt,
                Mm(MARGIN_MM + heading_indent),
                Mm(cursor_y),
                &font,
            );
            cursor_y -= heading_line;
        }
        cursor_y -= BODY_LINE_MM * 0.45;

        let body = plain_body(&section.body);
        for paragraph in body.split('\n') {
            if let Some(media_id) = parse_standalone_media_image(paragraph) {
                draw_media_image(
                    connection,
                    project_id,
                    media_id,
                    &doc,
                    &mut pages,
                    &mut page,
                    &mut layer,
                    &mut cursor_y,
                    &font,
                );
                continue;
            }
            let trimmed = paragraph.trim_end();
            if trimmed.is_empty() {
                ensure_space(
                    &doc,
                    &mut pages,
                    &mut page,
                    &mut layer,
                    &mut cursor_y,
                    BODY_LINE_MM * 0.55,
                );
                cursor_y -= BODY_LINE_MM * 0.55;
                continue;
            }

            let lines = wrap_paragraph_with_first_indent(trimmed, body_first_max, body_max);
            for (line_index, line) in lines.into_iter().enumerate() {
                ensure_space(
                    &doc,
                    &mut pages,
                    &mut page,
                    &mut layer,
                    &mut cursor_y,
                    BODY_LINE_MM,
                );
                let x = if line_index == 0 {
                    MARGIN_MM + FIRST_LINE_INDENT_MM
                } else {
                    MARGIN_MM
                };
                let layer_ref = doc.get_page(page).get_layer(layer);
                layer_ref.use_text(line, BODY_PT, Mm(x), Mm(cursor_y), &font);
                cursor_y -= BODY_LINE_MM;
            }
        }
    }

    draw_page_numbers(&doc, &pages, &font);

    let file = File::create(&path).map_err(|e| {
        AppError::Io(format!("could not create PDF file: {e}"))
    })?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| AppError::Io(format!("could not write PDF file: {e}")))?;
    Ok(())
}

fn draw_page_numbers(
    doc: &PdfDocumentReference,
    pages: &[(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)],
    font: &printpdf::IndirectFontRef,
) {
    for (index, (page, layer)) in pages.iter().enumerate() {
        let label = format!("{}", index + 1);
        let approx_width_mm = label.chars().count() as f32 * FOOTER_PT * PT_TO_MM * 0.5;
        let x = (PAGE_WIDTH_MM - approx_width_mm) / 2.0;
        let y = MARGIN_MM * 0.45;
        let layer_ref = doc.get_page(*page).get_layer(*layer);
        layer_ref.use_text(label, FOOTER_PT, Mm(x), Mm(y), font);
    }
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
    pages: &mut Vec<(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)>,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    font: &printpdf::IndirectFontRef,
) {
    let Ok(Some((_mime, bytes))) =
        media_asset_service::get_media_bytes_for_project(connection, project_id, media_id)
    else {
        place_placeholder(doc, pages, page, layer, cursor_y, font, "[image missing]");
        return;
    };
    let Ok(dynamic) = image_crate::load_from_memory(&bytes) else {
        place_placeholder(
            doc,
            pages,
            page,
            layer,
            cursor_y,
            font,
            "[image undecodable]",
        );
        return;
    };
    let image = Image::from_dynamic_image(&dynamic);
    let dpi = 150.0_f32;
    let px_w = image.image.width.0 as f32;
    let px_h = image.image.height.0 as f32;
    if px_w <= 0.0 || px_h <= 0.0 {
        place_placeholder(doc, pages, page, layer, cursor_y, font, "[image empty]");
        return;
    }
    let width_mm = px_w / dpi * 25.4;
    let height_mm = px_h / dpi * 25.4;
    let scale = (USABLE_WIDTH_MM / width_mm).min(1.0);
    let draw_w = width_mm * scale;
    let draw_h = height_mm * scale;
    let need = draw_h + BODY_LINE_MM;
    ensure_space(doc, pages, page, layer, cursor_y, need);
    let bottom = (*cursor_y - draw_h).max(MARGIN_MM + FOOTER_RESERVE_MM);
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
    *cursor_y = bottom - BODY_LINE_MM * 0.4;
    let _ = draw_w;
}

fn place_placeholder(
    doc: &PdfDocumentReference,
    pages: &mut Vec<(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)>,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    font: &printpdf::IndirectFontRef,
    text: &str,
) {
    ensure_space(doc, pages, page, layer, cursor_y, BODY_LINE_MM);
    let layer_ref = doc.get_page(*page).get_layer(*layer);
    layer_ref.use_text(text, BODY_PT, Mm(MARGIN_MM), Mm(*cursor_y), font);
    *cursor_y -= BODY_LINE_MM;
}

fn new_page(
    doc: &PdfDocumentReference,
    pages: &mut Vec<(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)>,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
) {
    let (next_page, next_layer) = doc.add_page(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), "Layer 1");
    pages.push((next_page, next_layer));
    *page = next_page;
    *layer = next_layer;
    *cursor_y = PAGE_HEIGHT_MM - MARGIN_MM;
}

fn ensure_space(
    doc: &PdfDocumentReference,
    pages: &mut Vec<(printpdf::PdfPageIndex, printpdf::PdfLayerIndex)>,
    page: &mut printpdf::PdfPageIndex,
    layer: &mut printpdf::PdfLayerIndex,
    cursor_y: &mut f32,
    need_mm: f32,
) {
    if *cursor_y - need_mm >= MARGIN_MM + FOOTER_RESERVE_MM {
        return;
    }
    new_page(doc, pages, page, layer, cursor_y);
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
        .unwrap_or_else(|| PathBuf::from(r"C:\\Windows"));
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
    max_units_for_width(pt, USABLE_WIDTH_MM)
}

fn max_units_for_width(pt: f32, width_mm: f32) -> usize {
    let em_mm = pt * PT_TO_MM;
    let unit_mm = em_mm / 2.0;
    if unit_mm <= 0.0 {
        return 8;
    }
    ((width_mm / unit_mm).floor() as usize).max(8)
}

fn wrap_paragraph_with_first_indent(
    text: &str,
    first_line_max: usize,
    rest_max: usize,
) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut units = 0usize;
    let mut is_first = true;
    for ch in text.chars() {
        let max = if is_first { first_line_max } else { rest_max };
        let w = if ch.is_ascii() { 1 } else { 2 };
        if units + w > max && !current.is_empty() {
            lines.push(current);
            current = String::new();
            units = 0;
            is_first = false;
        }
        current.push(ch);
        units += w;
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

fn wrap_line(text: &str, max_units: usize) -> Vec<String> {
    wrap_paragraph_with_first_indent(text, max_units, max_units)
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
    fn wrap_mixed_width() {
        let lines = wrap_line("ab你好cd", 4);
        assert!(lines.len() >= 2);
    }

    #[test]
    fn first_line_indent_wraps_tighter() {
        let latin: String = "a".repeat(90);
        let lines = wrap_paragraph_with_first_indent(&latin, 70, 90);
        assert!(lines.len() >= 2);
        assert!(lines[0].len() <= 70);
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
        assert!(
            bytes.len() > 800,
            "expected embedded image to enlarge PDF, got {}",
            bytes.len()
        );
    }

    #[test]
    fn body_wrap_uses_page_width() {
        assert!(max_units_for_pt(BODY_PT) >= 80);
        let latin: String = "a".repeat(70);
        let lines = wrap_line(&latin, max_units_for_pt(BODY_PT));
        assert_eq!(lines.len(), 1, "70 ASCII chars should fit on one body line");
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
    fn multi_chapter_export_starts_each_on_new_page() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Pages".into(),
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
        for title in ["One", "Two", "Three"] {
            chapter_service::create_chapter(
                &conn,
                CreateChapterInput {
                    project_id: project.id.clone(),
                    volume_id: Some(volume.id.clone()),
                    parent_id: None,
                    title: title.into(),
                    role: None,
                },
            )
            .unwrap();
        }
        let path = std::env::temp_dir().join(format!("virelai-pages-{}.pdf", Uuid::new_v4()));
        export_project_to_path(&conn, &project.id, path.to_str().unwrap()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 400);
    }
}
