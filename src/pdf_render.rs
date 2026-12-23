use crate::state::SearchHit;
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use pdfium_render::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct PdfRenderEngine {
    pdfium: Option<Pdfium>,
    pub init_error: Option<String>,
    /// Bounded texture cache keyed by (tab_id, page_idx, zoom_pct, rotation)
    cache: HashMap<(u64, usize, u32, i32), (TextureHandle, u64)>,
    tick: u64,
    max_entries: usize,
}

impl PdfRenderEngine {
    pub fn new() -> Self {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.to_path_buf());
                candidates.push(dir.join("vendor/pdfium"));
            }
        }
        candidates.push(PathBuf::from("vendor/pdfium"));
        candidates.push(PathBuf::from("."));

        let mut bound = None;
        for dir in &candidates {
            let lib_path = Pdfium::pdfium_platform_library_name_at_path(dir);
            if let Ok(bindings) = Pdfium::bind_to_library(lib_path) {
                bound = Some(Pdfium::new(bindings));
                break;
            }
        }
        if bound.is_none() {
            if let Ok(bindings) = Pdfium::bind_to_system_library() {
                bound = Some(Pdfium::new(bindings));
            }
        }

        match bound {
            Some(pdfium) => Self {
                pdfium: Some(pdfium),
                init_error: None,
                cache: HashMap::new(),
                tick: 0,
                max_entries: 18,
            },
            None => Self {
                pdfium: None,
                init_error: Some(
                    "pdfium library not found. Place pdfium.dll / libpdfium next to PDFCake executable."
                        .to_string(),
                ),
                cache: HashMap::new(),
                tick: 0,
                max_entries: 18,
            },
        }
    }

    pub fn is_ready(&self) -> bool {
        self.pdfium.is_some()
    }

    pub fn clear_tab(&mut self, tab_id: u64) {
        self.cache.retain(|k, _| k.0 != tab_id);
    }

    pub fn page_count_from_bytes(&self, bytes: &[u8], password: Option<&str>) -> Result<usize, String> {
        let pdfium = self.pdfium.as_ref().ok_or_else(|| self.init_error.clone().unwrap_or_default())?;
        let doc = pdfium
            .load_pdf_from_byte_slice(bytes, password)
            .map_err(|e| format!("PDFium load error: {e}"))?;
        Ok(doc.pages().len() as usize)
    }

    pub fn extract_outline_from_bytes(&self, bytes: &[u8], password: Option<&str>) -> Vec<(String, usize)> {
        let Some(pdfium) = self.pdfium.as_ref() else { return Vec::new() };
        let Ok(doc) = pdfium.load_pdf_from_byte_slice(bytes, password) else { return Vec::new() };
        let mut out = Vec::new();
        for b in doc.bookmarks().iter().take(120) {
            if let Some(title) = b.title() {
                let page_idx = b
                    .destination()
                    .and_then(|d| d.page_index().ok())
                    .map(|p| p as usize)
                    .unwrap_or(0);
                out.push((title, page_idx));
            }
        }
        out
    }

    pub fn render_page_texture(
        &mut self,
        ctx: &egui::Context,
        tab_id: u64,
        bytes: &[u8],
        password: Option<&str>,
        page_idx: usize,
        target_width_px: u32,
        extra_rotation: i32,
    ) -> Option<TextureHandle> {
        self.tick += 1;
        let bucket_w = (target_width_px / 32).max(4) * 32;
        let rot = extra_rotation.rem_euclid(360);
        let key = (tab_id, page_idx, bucket_w, rot);

        if let Some((tex, last_tick)) = self.cache.get_mut(&key) {
            *last_tick = self.tick;
            return Some(tex.clone());
        }

        let pdfium = self.pdfium.as_ref()?;
        let doc = pdfium.load_pdf_from_byte_slice(bytes, password).ok()?;
        let page = doc.pages().get(page_idx as u16).ok()?;

        let mut cfg = PdfRenderConfig::new()
            .set_target_width(bucket_w.clamp(96, 2800) as i32)
            .set_maximum_height(3200)
            .render_form_data(true)
            .render_annotations(true);
        cfg = match rot {
            90 => cfg.rotate(PdfPageRenderRotation::Degrees90, true),
            180 => cfg.rotate(PdfPageRenderRotation::Degrees180, true),
            270 => cfg.rotate(PdfPageRenderRotation::Degrees270, true),
            _ => cfg,
        };

        let bitmap = page.render_with_config(&cfg).ok()?;
        let w = bitmap.width() as usize;
        let h = bitmap.height() as usize;
        let rgba = bitmap.as_rgba_bytes();
        let img = ColorImage::from_rgba_unmultiplied([w, h], &rgba);
        let tex = ctx.load_texture(
            format!("pdfcake_{tab_id}_{page_idx}_{bucket_w}_{rot}"),
            img,
            TextureOptions::LINEAR,
        );

        if self.cache.len() >= self.max_entries {
            if let Some(oldest_key) = self
                .cache
                .iter()
                .min_by_key(|(_, (_, t))| *t)
                .map(|(k, _)| *k)
            {
                self.cache.remove(&oldest_key);
            }
        }
        self.cache.insert(key, (tex.clone(), self.tick));
        Some(tex)
    }

    pub fn search_hits(&self, bytes: &[u8], password: Option<&str>, query: &str) -> Vec<SearchHit> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let Some(pdfium) = self.pdfium.as_ref() else { return Vec::new() };
        let Ok(doc) = pdfium.load_pdf_from_byte_slice(bytes, password) else { return Vec::new() };

        let mut hits = Vec::new();
        for (idx, page) in doc.pages().iter().enumerate() {
            let pw = page.width().value.max(1.0);
            let ph = page.height().value.max(1.0);
            let Ok(text_page) = page.text() else { continue };
            let full = text_page.all();
            let lower = full.to_lowercase();
            let mut start = 0;
            while let Some(pos) = lower[start..].find(&needle) {
                let abs = start + pos;
                let s_start = abs.saturating_sub(18);
                let s_end = (abs + needle.len() + 26).min(full.len());
                let snippet = full
                    .get(s_start..s_end)
                    .unwrap_or(&needle)
                    .replace('\n', " ")
                    .replace('\r', " ")
                    .trim()
                    .to_string();

                // Locate approximate normalized rect from PDFium search API or fallback
                let mut rect = [0.06f32, 0.12f32, 0.45f32, 0.16f32];
                if let Ok(search) = text_page.search(&needle, &PdfSearchOptions::new()) {
                    if let Some(m) = search.iter(PdfSearchDirection::SearchForward).next() {
                        if let Some(seg) = m.iter().next() {
                            let b = seg.bounds();
                            let x0 = (b.left().value / pw).clamp(0.0_f32, 1.0_f32);
                            let x1 = (b.right().value / pw).clamp(0.0_f32, 1.0_f32);
                            let y0 = (1.0_f32 - b.top().value / ph).clamp(0.0_f32, 1.0_f32);
                            let y1 = (1.0_f32 - b.bottom().value / ph).clamp(0.0_f32, 1.0_f32);
                            rect = [x0, y0, x1.max(x0 + 0.04), y1.max(y0 + 0.018)];
                        }
                    }
                }

                hits.push(SearchHit {
                    page: idx,
                    snippet,
                    rect,
                });
                start = abs + needle.len();
                if hits.len() >= 120 {
                    return hits;
                }
            }
        }
        hits
    }

    pub fn save_first_page_thumb(&self, pdf_path: &Path, out_png: &Path) -> bool {
        let Some(pdfium) = self.pdfium.as_ref() else { return false };
        let Ok(doc) = pdfium.load_pdf_from_file(pdf_path, None) else { return false };
        let Ok(page) = doc.pages().get(0) else { return false };
        let cfg = PdfRenderConfig::new().set_target_width(240).set_maximum_height(320);
        let Ok(bitmap) = page.render_with_config(&cfg) else { return false };
        let img = bitmap.as_image().to_rgba8();
        if let Some(parent) = out_png.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        img.save(out_png).is_ok()
    }
}
