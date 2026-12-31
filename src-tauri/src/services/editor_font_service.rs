use std::fs;
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

pub const CUSTOM_FONT_STEM: &str = "editor-custom";
pub const CUSTOM_FONT_META_FILE: &str = "editor-custom.meta.json";
pub const MAX_CUSTOM_FONT_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFileFormat {
    Ttf,
    Otf,
    Woff,
    Woff2,
}

impl FontFileFormat {
    pub fn as_extension(self) -> &'static str {
        match self {
            Self::Ttf => "ttf",
            Self::Otf => "otf",
            Self::Woff => "woff",
            Self::Woff2 => "woff2",
        }
    }

    pub fn as_css_format(self) -> &'static str {
        match self {
            Self::Ttf => "truetype",
            Self::Otf => "opentype",
            Self::Woff => "woff",
            Self::Woff2 => "woff2",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "ttf" => Some(Self::Ttf),
            "otf" => Some(Self::Otf),
            "woff" => Some(Self::Woff),
            "woff2" => Some(Self::Woff2),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomEditorFontMeta {
    pub display_name: String,
    pub file_name: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CustomEditorFontPayload {
    pub display_name: String,
    pub format: String,
    pub data_base64: String,
}

fn fonts_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("fonts")
}

fn meta_path(app_data_dir: &Path) -> PathBuf {
    fonts_dir(app_data_dir).join(CUSTOM_FONT_META_FILE)
}

pub fn display_name_from_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Custom")
        .chars()
        .take(80)
        .collect()
}

fn clear_custom_font_files(fonts: &Path) -> Result<(), AppError> {
    if !fonts.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(fonts).map_err(|e| AppError::Io(e.to_string()))? {
        let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == CUSTOM_FONT_META_FILE
            || name.starts_with(&format!("{CUSTOM_FONT_STEM}."))
        {
            fs::remove_file(entry.path()).map_err(|e| AppError::Io(e.to_string()))?;
        }
    }
    Ok(())
}

pub fn clear_custom_editor_font(app_data_dir: &Path) -> Result<(), AppError> {
    clear_custom_font_files(&fonts_dir(app_data_dir))
}

pub fn import_custom_editor_font(
    app_data_dir: &Path,
    source_path: &Path,
) -> Result<CustomEditorFontMeta, AppError> {
    if !source_path.is_file() {
        return Err(AppError::Validation(
            "font file was not found or is not a file".to_string(),
        ));
    }
    let ext = source_path
        .extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| {
            AppError::Validation("font file must have an extension".to_string())
        })?;
    let format = FontFileFormat::from_extension(ext).ok_or_else(|| {
        AppError::Validation(
            "unsupported font type; use .ttf, .otf, .woff, or .woff2".to_string(),
        )
    })?;

    let meta = fs::metadata(source_path).map_err(|e| AppError::Io(e.to_string()))?;
    if meta.len() == 0 {
        return Err(AppError::Validation("font file is empty".to_string()));
    }
    if meta.len() > MAX_CUSTOM_FONT_BYTES {
        return Err(AppError::Validation(format!(
            "font file is too large (max {} MB)",
            MAX_CUSTOM_FONT_BYTES / (1024 * 1024)
        )));
    }

    let fonts = fonts_dir(app_data_dir);
    fs::create_dir_all(&fonts).map_err(|e| AppError::Io(e.to_string()))?;
    clear_custom_font_files(&fonts)?;

    let file_name = format!("{CUSTOM_FONT_STEM}.{}", format.as_extension());
    let dest = fonts.join(&file_name);
    fs::copy(source_path, &dest).map_err(|e| AppError::Io(e.to_string()))?;

    let stored = CustomEditorFontMeta {
        display_name: display_name_from_path(source_path),
        file_name,
        format: format.as_css_format().to_string(),
    };
    let meta_json = serde_json::to_string_pretty(&stored).map_err(|e| {
        AppError::Internal(format!("failed to serialize font meta: {e}"))
    })?;
    fs::write(meta_path(app_data_dir), meta_json).map_err(|e| AppError::Io(e.to_string()))?;
    Ok(stored)
}

pub fn read_custom_editor_font_meta(
    app_data_dir: &Path,
) -> Result<Option<CustomEditorFontMeta>, AppError> {
    let path = meta_path(app_data_dir);
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path).map_err(|e| AppError::Io(e.to_string()))?;
    let meta: CustomEditorFontMeta = serde_json::from_str(&raw).map_err(|e| {
        AppError::Validation(format!("custom font metadata is invalid: {e}"))
    })?;
    let font_path = fonts_dir(app_data_dir).join(&meta.file_name);
    if !font_path.is_file() {
        return Ok(None);
    }
    Ok(Some(meta))
}

pub fn load_custom_editor_font(
    app_data_dir: &Path,
) -> Result<Option<CustomEditorFontPayload>, AppError> {
    let Some(meta) = read_custom_editor_font_meta(app_data_dir)? else {
        return Ok(None);
    };
    let font_path = fonts_dir(app_data_dir).join(&meta.file_name);
    let bytes = fs::read(&font_path).map_err(|e| AppError::Io(e.to_string()))?;
    if bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some(CustomEditorFontPayload {
        display_name: meta.display_name,
        format: meta.format,
        data_base64: BASE64.encode(bytes),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("virelai-font-test-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn rejects_unsupported_extension() {
        let dir = temp_dir();
        let source = dir.join("bad.txt");
        fs::write(&source, b"not a font").unwrap();
        let err = import_custom_editor_font(&dir, &source).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_and_loads_ttf() {
        let dir = temp_dir();
        let source = dir.join("My Fancy Font.ttf");
        fs::write(&source, b"fake-ttf-bytes").unwrap();

        let meta = import_custom_editor_font(&dir, &source).unwrap();
        assert_eq!(meta.display_name, "My Fancy Font");
        assert_eq!(meta.file_name, "editor-custom.ttf");
        assert_eq!(meta.format, "truetype");

        let payload = load_custom_editor_font(&dir).unwrap().expect("payload");
        assert_eq!(payload.display_name, "My Fancy Font");
        assert_eq!(payload.format, "truetype");
        assert_eq!(BASE64.decode(&payload.data_base64).unwrap(), b"fake-ttf-bytes");

        clear_custom_editor_font(&dir).unwrap();
        assert!(load_custom_editor_font(&dir).unwrap().is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_replaces_previous_font() {
        let dir = temp_dir();
        let first = dir.join("one.otf");
        let second = dir.join("two.woff2");
        fs::write(&first, b"aaa").unwrap();
        fs::write(&second, b"bbb").unwrap();

        import_custom_editor_font(&dir, &first).unwrap();
        import_custom_editor_font(&dir, &second).unwrap();

        let fonts = fonts_dir(&dir);
        assert!(!fonts.join("editor-custom.otf").exists());
        assert!(fonts.join("editor-custom.woff2").exists());
        let payload = load_custom_editor_font(&dir).unwrap().unwrap();
        assert_eq!(payload.display_name, "two");
        assert_eq!(BASE64.decode(&payload.data_base64).unwrap(), b"bbb");
        let _ = fs::remove_dir_all(&dir);
    }
}
