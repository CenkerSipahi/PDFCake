use crate::i18n::I18n;
use crate::pdf_ops;
use crate::state::{ActiveModal, AppConfig, ModalInputs, PdfTab, SettingsSection, ToolMode};
use crate::theme::{PaletteId, ThemeColors, ThemeMode};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use std::path::PathBuf;

pub enum ModalAction {
    None,
    OpenPath(PathBuf),
    SetTool(ToolMode),
    StartTour,
    Status(String),
    ThemeChanged,
    ReloadTabPath(PathBuf),
}

#[allow(clippy::too_many_arguments)]
pub fn draw_modals(
    ctx: &egui::Context,
    c: &ThemeColors,
    i18n: &mut I18n,
    config: &mut AppConfig,
    modal: &mut ActiveModal,
    settings_section: &mut SettingsSection,
    inputs: &mut ModalInputs,
    active_tab: Option<&PdfTab>,
) -> ModalAction {
    let mut action = ModalAction::None;
    let mut open = *modal != ActiveModal::None;

    match *modal {
        ActiveModal::None => {}

        ActiveModal::Settings => {
            egui::Window::new(i18n.tr("settings"))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_size([740.0, 480.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(170.0);
                            for (sec, label) in [
                                (SettingsSection::General, i18n.tr("general")),
                                (SettingsSection::Customization, i18n.tr("customization")),
                                (SettingsSection::LanguagePacks, i18n.tr("language_packs")),
                                (SettingsSection::Shortcuts, i18n.tr("shortcuts")),
                                (SettingsSection::Updates, i18n.tr("updates")),
                            ] {
                                let active = *settings_section == sec;
                                if ui
                                    .add_sized(
                                        [162.0, 30.0],
                                        egui::Button::new(RichText::new(label).color(if active { c.accent_ink } else { c.text }))
                                            .fill(if active { c.accent } else { c.elevated })
                                            .corner_radius(CornerRadius::same(2)),
                                    )
                                    .clicked()
                                {
                                    *settings_section = sec;
                                }
                            }
                        });
                        ui.separator();

                        ui.vertical(|ui| {
                            ui.set_min_width(510.0);
                            ui.set_min_height(380.0);
                            match *settings_section {
                                SettingsSection::General => {
                                    ui.heading(i18n.tr("general"));
                                    ui.add_space(8.0);
                                    if ui.checkbox(&mut config.gapless_reading, i18n.tr("gapless")).changed() {
                                        config.save();
                                    }
                                    ui.add_space(10.0);
                                    if ui.button(i18n.tr("guided_tour")).clicked() {
                                        *modal = ActiveModal::None;
                                        action = ModalAction::StartTour;
                                    }
                                    ui.add_space(10.0);
                                    ui.label(RichText::new("Engine: Pure Rust (eframe/egui + Apache-2.0 PDFium + lopdf 0.42)").color(c.text_muted));
                                    ui.label(RichText::new("Single-process desktop runtime — zero WebView2 overhead.").color(c.text_muted));
                                }
                                SettingsSection::Customization => {
                                    ui.heading(i18n.tr("customization"));
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui.selectable_value(&mut config.theme_mode, ThemeMode::Dark, format!("🌙 {}", i18n.tr("dark_mode"))).changed()
                                            || ui.selectable_value(&mut config.theme_mode, ThemeMode::Light, format!("☀ {}", i18n.tr("light_mode"))).changed()
                                        {
                                            config.save();
                                            action = ModalAction::ThemeChanged;
                                        }
                                    });
                                    ui.add_space(14.0);
                                    ui.label(RichText::new("Color Palettes").strong());
                                    ui.add_space(6.0);
                                    for pal in PaletteId::ALL {
                                        let active = config.palette == pal;
                                        let sw = pal.swatches();
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add_sized(
                                                    [200.0, 30.0],
                                                    egui::Button::new(RichText::new(pal.name()).color(if active { c.accent_ink } else { c.text }))
                                                        .fill(if active { c.accent } else { c.elevated })
                                                        .corner_radius(CornerRadius::same(2)),
                                                )
                                                .clicked()
                                            {
                                                config.palette = pal;
                                                config.save();
                                                action = ModalAction::ThemeChanged;
                                            }
                                            for col in sw {
                                                let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
                                                ui.painter().rect_filled(r, CornerRadius::ZERO, col);
                                                ui.painter().rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, c.border), egui::StrokeKind::Inside);
                                            }
                                        });
                                        ui.add_space(4.0);
                                    }
                                }
                                SettingsSection::LanguagePacks => {
                                    ui.heading(i18n.tr("language_packs"));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("Active: {}", i18n.lang.to_uppercase())).strong().color(c.accent));
                                    ui.add_space(8.0);
                                    for (code, label) in [("en", "English (EN)"), ("tr", "Türkçe (TR)")] {
                                        ui.horizontal(|ui| {
                                            ui.label(label);
                                            if ui.button("Activate").clicked() {
                                                *i18n = crate::i18n::I18n::for_lang(code);
                                                config.lang = code.to_string();
                                                config.save();
                                                action = ModalAction::Status(format!("Language switched to {label}"));
                                            }
                                            if ui.button(i18n.tr("download_github")).clicked() {
                                                match pdf_ops::download_language_pack(code) {
                                                    Ok(pack) => {
                                                        i18n.apply_pack(code, pack);
                                                        config.lang = code.to_string();
                                                        config.save();
                                                        action = ModalAction::Status(format!("{label} downloaded from GitHub."));
                                                    }
                                                    Err(e) => {
                                                        action = ModalAction::Status(format!("GitHub pack error: {e}"));
                                                    }
                                                }
                                            }
                                        });
                                        ui.add_space(4.0);
                                    }
                                }
                                SettingsSection::Shortcuts => {
                                    ui.heading(i18n.tr("shortcuts"));
                                    ui.add_space(6.0);
                                    for (k, d) in [
                                        ("Ctrl + O", "Open PDF"),
                                        ("Ctrl + S", "Save PDF"),
                                        ("Ctrl + Z / Y", "Undo / Redo edit"),
                                        ("Ctrl + B", "Toggle Preview sidebar"),
                                        ("Ctrl + F", "Find text in PDF"),
                                        ("Ctrl + T", "Find tools palette"),
                                        ("Left / Right", "Previous / Next page (Single-page mode)"),
                                        ("Ctrl + Wheel", "Zoom in / out"),
                                    ] {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(k).monospace().strong().color(c.accent));
                                            ui.label(d);
                                        });
                                    }
                                }
                                SettingsSection::Updates => {
                                    ui.heading(i18n.tr("updates"));
                                    ui.add_space(6.0);
                                    ui.label(format!("Installed: v{}", env!("CARGO_PKG_VERSION")));
                                    if ui.button(i18n.tr("check_updates")).clicked() {
                                        inputs.update_info = Some(pdf_ops::check_for_updates());
                                    }
                                    if let Some(info) = &inputs.update_info {
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(format!("Latest: v{}", info.latest_version)).color(c.accent));
                                        ui.add_space(6.0);
                                        ui.label(RichText::new("Changelog / Release Notes:").strong());
                                        egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                                            ui.label(&info.release_notes);
                                        });
                                        if ui.button("Open GitHub Releases").clicked() {
                                            let _ = open::that(&info.release_url);
                                        }
                                    }
                                }
                            }
                        });
                    });
                    ui.separator();
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("© 2026 Cenker Sipahi · PDFCake (MIT License)").size(10.5).color(c.text_muted));
                    });
                });
        }

        ActiveModal::Metadata => {
            egui::Window::new(i18n.tr("metadata")).open(&mut open).collapsible(false).default_width(420.0).show(ctx, |ui| {
                if let Some(tab) = active_tab {
                    if let Some(meta) = &tab.metadata {
                        for (k, v) in [
                            ("Title", meta.title.as_deref().unwrap_or("—")),
                            ("Author", meta.author.as_deref().unwrap_or("—")),
                            ("Subject", meta.subject.as_deref().unwrap_or("—")),
                            ("Creator", meta.creator.as_deref().unwrap_or("—")),
                            ("Producer", meta.producer.as_deref().unwrap_or("—")),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{k}:")).strong());
                                ui.label(v);
                            });
                        }
                        ui.label(format!("Pages: {}", meta.page_count));
                    }
                    ui.add_space(8.0);
                    if ui.button(i18n.tr("strip_meta")).clicked() {
                        if let Some(dest) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("clean.pdf").save_file() {
                            match pdf_ops::strip_metadata(&tab.path, &dest) {
                                Ok(_) => action = ModalAction::Status("Metadata stripped & saved.".into()),
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    }
                }
            });
        }

        ActiveModal::Tools => {
            egui::Window::new(i18n.tr("tools")).open(&mut open).collapsible(false).default_width(440.0).show(ctx, |ui| {
                if ui.button(format!("＋  {}", i18n.tr("merge"))).clicked() {
                    if let Some(files) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_files() {
                        if files.len() >= 2 {
                            if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("merged.pdf").save_file() {
                                match pdf_ops::merge_pdfs(&files, &out) {
                                    Ok(_) => action = ModalAction::OpenPath(out),
                                    Err(e) => action = ModalAction::Status(e),
                                }
                            }
                        }
                    }
                }
                if let Some(tab) = active_tab {
                    ui.separator();
                    ui.label(i18n.tr("split"));
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut inputs.split_range);
                        if ui.button("Extract").clicked() {
                            match pdf_ops::parse_page_range(&inputs.split_range, tab.page_count) {
                                Ok(pages) => {
                                    if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("extracted.pdf").save_file() {
                                        match pdf_ops::split_pdf(&tab.path, &pages, &out) {
                                            Ok(_) => action = ModalAction::OpenPath(out),
                                            Err(e) => action = ModalAction::Status(e),
                                        }
                                    }
                                }
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        for prof in ["web", "balanced", "print"] {
                            if ui.button(format!("{} ({prof})", i18n.tr("compress"))).clicked() {
                                if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("compressed.pdf").save_file() {
                                    match pdf_ops::compress_pdf(&tab.path, &out, prof) {
                                        Ok(r) => action = ModalAction::Status(format!("Compressed: -{}%", r.saved_percent)),
                                        Err(e) => action = ModalAction::Status(e),
                                    }
                                }
                            }
                        }
                    });
                    ui.separator();
                    if ui.button(i18n.tr("export_text")).clicked() {
                        if let Ok(pages) = pdf_ops::extract_pdf_text(&tab.path) {
                            let content = pages.iter().enumerate().map(|(i, t)| format!("## Page {}\n\n{t}", i + 1)).collect::<Vec<_>>().join("\n\n---\n\n");
                            if let Some(out) = rfd::FileDialog::new().add_filter("Markdown", &["md", "txt"]).set_file_name("extracted.md").save_file() {
                                let _ = std::fs::write(&out, content);
                                action = ModalAction::Status("Text exported.".into());
                            }
                        }
                    }
                }
            });
        }

        ActiveModal::Compare => {
            egui::Window::new(i18n.tr("compare")).open(&mut open).collapsible(false).default_size([640.0, 420.0]).show(ctx, |ui| {
                if let Some(tab) = active_tab {
                    ui.horizontal(|ui| {
                        if ui.button("Choose second PDF...").clicked() {
                            inputs.compare_path = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file();
                        }
                        if let Some(ref p) = inputs.compare_path {
                            ui.label(p.file_name().unwrap_or_default().to_string_lossy().to_string());
                            if ui.button("Run Diff (Rust)").clicked() {
                                match pdf_ops::compare_pdfs(&tab.path, p) {
                                    Ok(d) => inputs.compare_diffs = d,
                                    Err(e) => action = ModalAction::Status(e),
                                }
                            }
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for pd in &inputs.compare_diffs {
                            if pd.additions == 0 && pd.deletions == 0 { continue; }
                            ui.label(RichText::new(format!("Page {}  (+{} / -{})", pd.page, pd.additions, pd.deletions)).strong());
                            for line in &pd.lines {
                                let col = match line.kind.as_str() {
                                    "add" => Color32::from_rgb(67, 180, 120),
                                    "del" => Color32::from_rgb(230, 80, 80),
                                    _ => c.text_muted,
                                };
                                let prefix = match line.kind.as_str() { "add" => "+ ", "del" => "- ", _ => "  " };
                                ui.label(RichText::new(format!("{prefix}{}", line.text)).monospace().size(11.0).color(col));
                            }
                        }
                    });
                }
            });
        }

        ActiveModal::Protect => {
            egui::Window::new(i18n.tr("encrypt")).open(&mut open).collapsible(false).default_width(380.0).show(ctx, |ui| {
                if let Some(tab) = active_tab {
                    ui.label("Open key (user):");
                    ui.add(egui::TextEdit::singleline(&mut inputs.encrypt_user_pw).password(true));
                    ui.label("Owner key (optional):");
                    ui.add(egui::TextEdit::singleline(&mut inputs.encrypt_owner_pw).password(true));
                    if ui.button("AES-256 Encrypt & Save").clicked() {
                        if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("encrypted.pdf").save_file() {
                            match pdf_ops::encrypt_pdf(&tab.path, &out, &inputs.encrypt_user_pw, &inputs.encrypt_owner_pw) {
                                Ok(_) => action = ModalAction::Status("Encrypted PDF saved (AES-256).".into()),
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    }
                    ui.separator();
                    ui.label("Unlock key:");
                    ui.add(egui::TextEdit::singleline(&mut inputs.decrypt_pw).password(true));
                    if ui.button(i18n.tr("decrypt")).clicked() {
                        if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("decrypted.pdf").save_file() {
                            match pdf_ops::decrypt_pdf(&tab.path, &out, &inputs.decrypt_pw) {
                                Ok(_) => action = ModalAction::OpenPath(out),
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    }
                }
            });
        }

        ActiveModal::HeaderFooter => {
            egui::Window::new(i18n.tr("header_footer")).open(&mut open).collapsible(false).default_width(420.0).show(ctx, |ui| {
                if let Some(tab) = active_tab {
                    ui.label("Tokens: {page} and {total}");
                    ui.horizontal(|ui| { ui.text_edit_singleline(&mut inputs.hf_left); ui.text_edit_singleline(&mut inputs.hf_center); ui.text_edit_singleline(&mut inputs.hf_right); });
                    ui.horizontal(|ui| { ui.text_edit_singleline(&mut inputs.hf_fleft); ui.text_edit_singleline(&mut inputs.hf_fcenter); ui.text_edit_singleline(&mut inputs.hf_fright); });
                    if ui.button("Apply & Save").clicked() {
                        if let Some(out) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name("numbered.pdf").save_file() {
                            match pdf_ops::add_header_footer(&tab.path, &out, &inputs.hf_left, &inputs.hf_center, &inputs.hf_right, &inputs.hf_fleft, &inputs.hf_fcenter, &inputs.hf_fright) {
                                Ok(_) => action = ModalAction::ReloadTabPath(out),
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    }
                }
            });
        }

        ActiveModal::Ocr => {
            egui::Window::new(i18n.tr("ocr")).open(&mut open).collapsible(false).default_width(440.0).show(ctx, |ui| {
                ui.label("Offline Tesseract CLI OCR (tur+eng / tur / eng)");
                ui.text_edit_singleline(&mut inputs.ocr_lang);
                if ui.button("Run OCR on selected PNG image...").clicked() {
                    if let Some(img) = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg"]).pick_file() {
                        if let Ok(bytes) = std::fs::read(img) {
                            match pdf_ops::run_ocr_local(&bytes, &inputs.ocr_lang) {
                                Ok(txt) => inputs.ocr_output = txt,
                                Err(e) => action = ModalAction::Status(e),
                            }
                        }
                    }
                }
                ui.text_edit_multiline(&mut inputs.ocr_output);
            });
        }

        ActiveModal::ToolFinder => {
            egui::Window::new(i18n.tr("find_tools"))
                .open(&mut open)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
                .default_width(420.0)
                .show(ctx, |ui| {
                    let resp = ui.text_edit_singleline(&mut inputs.tool_query);
                    resp.request_focus();
                    ui.separator();
                    let q = inputs.tool_query.trim().to_lowercase();
                    for (name, m, t) in [
                        ("Tools (Merge / Split / Compress)", Some(ActiveModal::Tools), None),
                        ("Compare PDFs (Diff)", Some(ActiveModal::Compare), None),
                        ("AES-256 Lock / Unlock", Some(ActiveModal::Protect), None),
                        ("Metadata Inspector & Strip", Some(ActiveModal::Metadata), None),
                        ("Header & Footer ({page}/{total})", Some(ActiveModal::HeaderFooter), None),
                        ("Offline OCR", Some(ActiveModal::Ocr), None),
                        ("Interactive Watermark", None, Some(ToolMode::Watermark)),
                        ("Highlight (3 Modes)", None, Some(ToolMode::Highlight)),
                        ("Freehand Pen", None, Some(ToolMode::Draw)),
                        ("Settings & Palettes", Some(ActiveModal::Settings), None),
                    ] {
                        if q.is_empty() || name.to_lowercase().contains(&q) {
                            if ui.button(name).clicked() {
                                if let Some(nm) = m { *modal = nm; }
                                if let Some(nt) = t { action = ModalAction::SetTool(nt); *modal = ActiveModal::None; }
                            }
                        }
                    }
                });
        }
    }

    if !open {
        *modal = ActiveModal::None;
    }

    action
}
