use crate::i18n::app_config_dir;
use crate::pdf_ops::{PageDiffResult, PdfMetadata, UpdateInfo};
use crate::theme::{PaletteId, ThemeMode};
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme_mode: ThemeMode,
    pub palette: PaletteId,
    pub lang: String,
    pub walkthrough_done: bool,
    pub gapless_reading: bool,
    pub recents: Vec<RecentFile>,
    pub last_session: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            palette: PaletteId::CrimsonMint,
            lang: crate::i18n::read_installer_lang().unwrap_or_else(|| "en".to_string()),
            walkthrough_done: false,
            gapless_reading: false,
            recents: Vec::new(),
            last_session: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        app_config_dir().map(|d| d.join("config.json"))
    }

    pub fn thumbs_dir() -> Option<PathBuf> {
        app_config_dir().map(|d| d.join("thumbs"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(dir) = app_config_dir() {
            let _ = fs::create_dir_all(&dir);
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(dir.join("config.json"), json);
            }
        }
    }

    pub fn record_recent(&mut self, path: &Path, page_count: u32, thumb_path: Option<String>) {
        let path_str = path.to_string_lossy().to_string();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path_str.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        self.recents.retain(|r| r.path != path_str);
        self.recents.insert(
            0,
            RecentFile {
                name,
                path: path_str,
                page_count,
                thumb_path,
                last_opened: now,
            },
        );
        self.recents.truncate(12);
        self.save();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFile {
    pub name: String,
    pub path: String,
    pub page_count: u32,
    pub thumb_path: Option<String>,
    pub last_opened: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolMode {
    Cursor,
    Highlight,
    Draw,
    Note,
    TextBox,
    Redact,
    Watermark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightSubMode {
    TextSelect,
    FreeCrop,
    FreehandPen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Customization,
    LanguagePacks,
    Shortcuts,
    Updates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Settings,
    Metadata,
    Tools,
    Compare,
    Protect,
    Ocr,
    HeaderFooter,
    ToolFinder,
}

#[derive(Debug, Clone)]
pub enum AnnotationKind {
    HighlightRect { w: f32, h: f32 },
    Freehand { points: Vec<[f32; 2]> },
    Note { text: String },
    TextBox { text: String, font_size: f32, bold: bool },
    RedactRect { w: f32, h: f32 },
}

#[derive(Debug, Clone)]
pub struct Annotation {
    pub id: u64,
    pub page: usize, // 0-based
    pub x: f32,      // normalized 0..1
    pub y: f32,      // normalized 0..1
    pub color: [u8; 4],
    pub thickness: f32,
    pub kind: AnnotationKind,
}

impl Annotation {
    pub fn color32(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(self.color[0], self.color[1], self.color[2], self.color[3])
    }
}

#[derive(Debug, Clone)]
pub struct InteractiveWatermark {
    pub active: bool,
    pub is_image: bool,
    pub text: String,
    pub image_path: Option<PathBuf>,
    pub x: f32, // normalized center 0..1
    pub y: f32,
    pub scale: f32, // relative size 0.2..3.0
    pub opacity: f32,
    pub angle: f32,
    pub color: [u8; 3],
}

impl Default for InteractiveWatermark {
    fn default() -> Self {
        Self {
            active: false,
            is_image: false,
            text: "CONFIDENTIAL".to_string(),
            image_path: None,
            x: 0.5,
            y: 0.5,
            scale: 1.0,
            opacity: 0.28,
            angle: 35.0,
            color: [186, 18, 0],
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page: usize, // 0-based
    pub snippet: String,
    /// Normalized bounding box (x0, y0, x1, y1) inside page
    pub rect: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct PdfTab {
    pub id: u64,
    pub title: String,
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    pub page_count: usize,
    pub current_page: usize, // 0-based
    pub zoom: f32,           // 0.5..=2.0 (or manual override 0.25..=4.0)
    pub zoom_text: String,
    pub rotation_by_page: Vec<i32>,
    pub page_order: Vec<usize>,
    pub dirty: bool,
    pub annotations: Vec<Annotation>,
    pub undo_stack: Vec<Vec<Annotation>>,
    pub redo_stack: Vec<Vec<Annotation>>,
    pub selected_ann_id: Option<u64>,
    pub search_query: String,
    pub search_hits: Vec<SearchHit>,
    pub active_hit_idx: usize,
    pub password: Option<String>,
    pub metadata: Option<PdfMetadata>,
    pub outline: Vec<(String, usize)>,
}

impl PdfTab {
    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.annotations.clone());
        if self.undo_stack.len() > 80 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.annotations.clone());
            self.annotations = prev;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.annotations.clone());
            self.annotations = next;
            self.dirty = true;
            true
        } else {
            false
        }
    }
}

#[derive(Default)]
pub struct ModalInputs {
    pub split_range: String,
    pub encrypt_user_pw: String,
    pub encrypt_owner_pw: String,
    pub decrypt_pw: String,
    pub hf_left: String,
    pub hf_center: String,
    pub hf_right: String,
    pub hf_fleft: String,
    pub hf_fcenter: String,
    pub hf_fright: String,
    pub ocr_lang: String,
    pub ocr_output: String,
    pub compare_path: Option<PathBuf>,
    pub compare_diffs: Vec<PageDiffResult>,
    pub tool_query: String,
    pub update_info: Option<UpdateInfo>,
    pub note_draft: String,
    pub text_draft: String,
    pub edit_font_size: f32,
    pub edit_bold: bool,
    pub edit_color: [u8; 3],
    pub pw_prompt_path: Option<PathBuf>,
    pub pw_prompt_input: String,
}

impl ModalInputs {
    pub fn new() -> Self {
        Self {
            split_range: "1".to_string(),
            hf_fleft: "PDFCake".to_string(),
            hf_fright: "{page} / {total}".to_string(),
            ocr_lang: "tur+eng".to_string(),
            edit_font_size: 16.0,
            edit_bold: false,
            edit_color: [31, 36, 45],
            ..Default::default()
        }
    }
}
