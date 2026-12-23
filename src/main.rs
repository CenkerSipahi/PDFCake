#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod pdf_ops;
mod pdf_render;
mod state;
mod theme;
mod ui;

use eframe::egui;
use i18n::{app_config_dir, I18n};
use pdf_render::PdfRenderEngine;
use state::{
    ActiveModal, AppConfig, HighlightSubMode, InteractiveWatermark, ModalInputs, PdfTab,
    SettingsSection, ToolMode,
};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

struct PdfCakeApp {
    config: AppConfig,
    i18n: I18n,
    renderer: PdfRenderEngine,
    tabs: Vec<PdfTab>,
    active_tab_idx: Option<usize>,
    showing_home: bool,
    sidebar_open: bool,
    show_outline: bool,
    edit_ribbon_open: bool,
    book_view: bool,
    tool: ToolMode,
    hl_sub: HighlightSubMode,
    hl_color: [u8; 3],
    hl_thickness: f32,
    pen_color: [u8; 3],
    pen_thickness: f32,
    hl_popup: bool,
    pen_popup: bool,
    watermark: InteractiveWatermark,
    modal: ActiveModal,
    settings_section: SettingsSection,
    inputs: ModalInputs,
    walkthrough_open: bool,
    walkthrough_step: usize,
    search_focus_req: bool,
    next_id: u64,
    drag_source: Option<usize>,
    active_draw: Option<(usize, Vec<[f32; 2]>)>,
    active_rect: Option<(usize, [f32; 2], [f32; 2])>,
    dragging_ann: Option<(u64, [f32; 2])>,
    inline_prompt_pos: Option<(usize, [f32; 2], bool)>,
    home_thumbs: HashMap<String, egui::TextureHandle>,
    status: Option<(String, std::time::Instant)>,
    ipc_rx: Receiver<PathBuf>,
}

impl PdfCakeApp {
    fn new(cc: &eframe::CreationContext<'_>, startup_paths: Vec<PathBuf>, ipc_rx: Receiver<PathBuf>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let config = AppConfig::load();
        let i18n = I18n::load_initial(Some(&config.lang));
        theme::apply_egui_theme(&cc.egui_ctx, config.theme_mode, config.palette);

        let mut app = Self {
            config,
            i18n,
            renderer: PdfRenderEngine::new(),
            tabs: Vec::new(),
            active_tab_idx: None,
            showing_home: true,
            sidebar_open: true,
            show_outline: false,
            edit_ribbon_open: false,
            book_view: false,
            tool: ToolMode::Cursor,
            hl_sub: HighlightSubMode::TextSelect,
            hl_color: [255, 224, 102],
            hl_thickness: 14.0,
            pen_color: [186, 18, 0],
            pen_thickness: 3.0,
            hl_popup: false,
            pen_popup: false,
            watermark: InteractiveWatermark::default(),
            modal: ActiveModal::None,
            settings_section: SettingsSection::General,
            inputs: ModalInputs::new(),
            walkthrough_open: false,
            walkthrough_step: 0,
            search_focus_req: false,
            next_id: 1,
            drag_source: None,
            active_draw: None,
            active_rect: None,
            dragging_ann: None,
            inline_prompt_pos: None,
            home_thumbs: HashMap::new(),
            status: None,
            ipc_rx,
        };

        for p in startup_paths {
            app.open_pdf_path(&p);
        }
        app
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status = Some((msg.into(), std::time::Instant::now()));
    }

    fn open_pdf_path(&mut self, path: &Path) {
        if let Some(existing) = self.tabs.iter().position(|t| t.path == path) {
            self.active_tab_idx = Some(existing);
            self.showing_home = false;
            return;
        }
        let bytes = match pdf_ops::read_pdf_file(path) {
            Ok(b) => b,
            Err(e) => {
                self.set_status(e);
                return;
            }
        };
        let page_count = match self.renderer.page_count_from_bytes(&bytes, None) {
            Ok(n) => n,
            Err(e) => {
                if e.to_lowercase().contains("password") {
                    self.inputs.pw_prompt_path = Some(path.to_path_buf());
                    self.set_status("Password required.");
                } else {
                    self.set_status(e);
                }
                return;
            }
        };
        let outline = self.renderer.extract_outline_from_bytes(&bytes, None);
        let metadata = pdf_ops::get_metadata(path).ok();
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "document.pdf".to_string());

        let id = self.next_id;
        self.next_id += 1;

        // Generate cached first-page thumbnail for Home screen!
        let thumb_path = AppConfig::thumbs_dir().and_then(|dir| {
            let safe = format!("{:x}.png", fnv1a(path.to_string_lossy().as_bytes()));
            let out = dir.join(safe);
            if self.renderer.save_first_page_thumb(path, &out) {
                Some(out.to_string_lossy().to_string())
            } else {
                None
            }
        });

        self.config.record_recent(path, page_count as u32, thumb_path);

        self.tabs.push(PdfTab {
            id,
            title,
            path: path.to_path_buf(),
            bytes,
            page_count,
            current_page: 0,
            zoom: 1.0,
            zoom_text: "100%".to_string(),
            rotation_by_page: vec![0; page_count],
            page_order: (0..page_count).collect(),
            dirty: false,
            annotations: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selected_ann_id: None,
            search_query: String::new(),
            search_hits: Vec::new(),
            active_hit_idx: 0,
            password: None,
            metadata,
            outline,
        });
        self.active_tab_idx = Some(self.tabs.len() - 1);
        self.showing_home = false;
        self.persist_session();

        // Trigger Walkthrough on the FIRST time any PDF is opened!
        if !self.config.walkthrough_done {
            self.walkthrough_open = true;
            self.walkthrough_step = 0;
        }
    }

    fn persist_session(&mut self) {
        self.config.last_session = self
            .tabs
            .iter()
            .map(|t| t.path.to_string_lossy().to_string())
            .collect();
        self.config.save();
    }

    fn save_active(&mut self, save_as: bool) {
        let Some(idx) = self.active_tab_idx else { return };
        let target = if save_as {
            rfd::FileDialog::new()
                .add_filter("PDF", &["pdf"])
                .set_file_name(&self.tabs[idx].title)
                .save_file()
        } else {
            Some(self.tabs[idx].path.clone())
        };
        let Some(out_path) = target else { return };
        let wm = if self.watermark.active { Some(&self.watermark) } else { None };
        let res = pdf_ops::save_with_annotations(
            &self.tabs[idx].path,
            &out_path,
            &self.tabs[idx].annotations,
            wm,
            &self.tabs[idx].rotation_by_page,
        );
        match res {
            Ok(_) => {
                if let Ok(bytes) = pdf_ops::read_pdf_file(&out_path) {
                    self.renderer.clear_tab(self.tabs[idx].id);
                    self.tabs[idx].bytes = bytes;
                    self.tabs[idx].path = out_path;
                    self.tabs[idx].dirty = false;
                    self.tabs[idx].annotations.clear();
                    self.watermark.active = false;
                    if self.tool == ToolMode::Watermark { self.tool = ToolMode::Cursor; }
                    self.set_status("Saved.");
                }
            }
            Err(e) => self.set_status(e),
        }
    }
}

impl eframe::App for PdfCakeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle incoming single-instance IPC "Open With" files
        while let Ok(p) = self.ipc_rx.try_recv() {
            self.open_pdf_path(&p);
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // Global Drag-and-Drop PDF anywhere opens in a new tab!
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .filter(|p| pdf_ops::has_pdf_extension(p))
                .collect()
        });
        for p in dropped {
            self.open_pdf_path(&p);
        }

        // Global keyboard shortcuts
        let (open_sc, save_sc, undo_sc, redo_sc, sidebar_sc, find_sc, tools_sc, prev_pg, next_pg, esc_sc) =
            ctx.input(|i| {
                let m = i.modifiers.ctrl || i.modifiers.command;
                (
                    m && i.key_pressed(egui::Key::O),
                    m && i.key_pressed(egui::Key::S),
                    m && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                    m && (i.key_pressed(egui::Key::Y) || (i.modifiers.shift && i.key_pressed(egui::Key::Z))),
                    m && i.key_pressed(egui::Key::B),
                    m && i.key_pressed(egui::Key::F),
                    m && i.key_pressed(egui::Key::T),
                    !i.modifiers.any() && i.key_pressed(egui::Key::ArrowLeft),
                    !i.modifiers.any() && i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::Escape),
                )
            });

        if open_sc {
            if let Some(files) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_files() {
                for f in files { self.open_pdf_path(&f); }
            }
        }
        if save_sc { self.save_active(false); }
        if sidebar_sc && !self.showing_home && self.active_tab_idx.is_some() {
            self.sidebar_open = !self.sidebar_open;
        }
        if find_sc && !self.showing_home && self.active_tab_idx.is_some() {
            self.search_focus_req = true;
        }
        if tools_sc { self.modal = ActiveModal::ToolFinder; }
        if esc_sc {
            if self.walkthrough_open {
                self.walkthrough_open = false;
                self.config.walkthrough_done = true;
                self.config.save();
            } else {
                self.modal = ActiveModal::None;
                self.hl_popup = false;
                self.pen_popup = false;
            }
        }
        if let Some(idx) = self.active_tab_idx {
            if undo_sc { self.tabs[idx].undo(); }
            if redo_sc { self.tabs[idx].redo(); }
            if !self.showing_home && !self.book_view && !ctx.wants_keyboard_input() {
                if prev_pg && self.tabs[idx].current_page > 0 {
                    self.tabs[idx].current_page -= 1;
                }
                if next_pg && self.tabs[idx].current_page + 1 < self.tabs[idx].page_count {
                    self.tabs[idx].current_page += 1;
                }
            }
        }

        let colors = theme::apply_egui_theme(ctx, self.config.theme_mode, self.config.palette);

        // Top Bar
        let top = ui::topbar::draw_topbar(
            ctx,
            &colors,
            &self.i18n,
            &mut self.tabs,
            self.active_tab_idx,
            self.showing_home,
            self.edit_ribbon_open,
            self.sidebar_open,
            &mut self.inputs,
            &mut self.search_focus_req,
        );

        if top.open_dialog {
            if let Some(files) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_files() {
                for f in files { self.open_pdf_path(&f); }
            }
        }
        if top.go_home { self.showing_home = true; }
        if let Some(idx) = top.select_tab {
            self.active_tab_idx = Some(idx);
            self.showing_home = false;
        }
        if let Some(idx) = top.close_tab {
            let removed = self.tabs.remove(idx);
            self.renderer.clear_tab(removed.id);
            self.active_tab_idx = if self.tabs.is_empty() {
                self.showing_home = true;
                None
            } else {
                Some(idx.min(self.tabs.len() - 1))
            };
            self.persist_session();
        }
        if top.save { self.save_active(false); }
        if top.save_as { self.save_active(true); }
        if top.toggle_edit_ribbon { self.edit_ribbon_open = !self.edit_ribbon_open; }
        if top.toggle_sidebar { self.sidebar_open = !self.sidebar_open; }
        if let Some(m) = top.open_modal { self.modal = m; }
        if let Some(t) = top.set_tool { self.tool = t; }
        if top.undo { if let Some(i) = self.active_tab_idx { self.tabs[i].undo(); } }
        if top.redo { if let Some(i) = self.active_tab_idx { self.tabs[i].redo(); } }
        if top.start_tour && !self.showing_home && self.active_tab_idx.is_some() {
            self.walkthrough_open = true;
            self.walkthrough_step = 0;
        }
        if top.run_search {
            if let Some(i) = self.active_tab_idx {
                let q = self.tabs[i].search_query.clone();
                let hits = self.renderer.search_hits(&self.tabs[i].bytes, self.tabs[i].password.as_deref(), &q);
                if let Some(first) = hits.first() {
                    self.tabs[i].current_page = first.page;
                }
                self.tabs[i].search_hits = hits;
                self.tabs[i].active_hit_idx = 0;
            }
        }
        if let Some(hi) = top.jump_hit {
            if let Some(i) = self.active_tab_idx {
                if let Some(hit) = self.tabs[i].search_hits.get(hi) {
                    self.tabs[i].current_page = hit.page;
                    self.tabs[i].active_hit_idx = hi;
                }
            }
        }

        // Main content: Home Screen OR Sidebar + Viewport
        let mut sidebar_rect = egui::Rect::NOTHING;
        let mut vp_out = ui::viewport::ViewportOutput::default();

        if self.showing_home || self.active_tab_idx.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                match ui::home::draw_home(ui, ctx, &colors, self.config.theme_mode, &self.i18n, &self.config, &mut self.home_thumbs) {
                    ui::home::HomeAction::OpenDialog => {
                        if let Some(files) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_files() {
                            for f in files { self.open_pdf_path(&f); }
                        }
                    }
                    ui::home::HomeAction::OpenPath(p) => self.open_pdf_path(&p),
                    ui::home::HomeAction::RestoreSession => {
                        let paths: Vec<PathBuf> = self.config.last_session.iter().map(PathBuf::from).collect();
                        for p in paths { self.open_pdf_path(&p); }
                    }
                    ui::home::HomeAction::ClearHistory => {
                        self.config.recents.clear();
                        self.config.save();
                        self.home_thumbs.clear();
                    }
                    ui::home::HomeAction::None => {}
                }
            });
        } else if let Some(idx) = self.active_tab_idx {
            if self.sidebar_open {
                let sb = ui::sidebar::draw_sidebar(
                    ctx,
                    &colors,
                    &self.i18n,
                    &mut self.renderer,
                    &self.tabs[idx],
                    &mut self.show_outline,
                    &mut self.drag_source,
                );
                sidebar_rect = sb.panel_rect;
                if let Some(p) = sb.jump_page {
                    self.tabs[idx].current_page = p.min(self.tabs[idx].page_count.saturating_sub(1));
                }
                if let Some((from, to)) = sb.reorder {
                    if from < self.tabs[idx].page_order.len() && to < self.tabs[idx].page_order.len() {
                        let item = self.tabs[idx].page_order.remove(from);
                        self.tabs[idx].page_order.insert(to, item);
                        self.tabs[idx].dirty = true;
                        self.tabs[idx].current_page = to;
                    }
                }
            }

            vp_out = ui::viewport::draw_viewport(
                ctx,
                &colors,
                &self.i18n,
                &mut self.renderer,
                &mut self.tabs[idx],
                &mut self.tool,
                &mut self.hl_sub,
                &mut self.hl_color,
                &mut self.hl_thickness,
                &mut self.pen_color,
                &mut self.pen_thickness,
                &mut self.hl_popup,
                &mut self.pen_popup,
                &mut self.book_view,
                &mut self.config.gapless_reading,
                &mut self.watermark,
                &mut self.inputs,
                &mut self.next_id,
                &mut self.active_draw,
                &mut self.active_rect,
                &mut self.dragging_ann,
                &mut self.inline_prompt_pos,
            );
            if vp_out.confirm_watermark {
                self.save_active(false);
            }
            if vp_out.pick_watermark_image {
                if let Some(p) = rfd::FileDialog::new().add_filter("Image", &["png", "jpg", "jpeg"]).pick_file() {
                    self.watermark.image_path = Some(p);
                    self.watermark.is_image = true;
                }
            }
            if let Some(msg) = vp_out.status_msg {
                self.set_status(msg);
            }
        }

        // Modals
        let active_ref = self.active_tab_idx.and_then(|i| self.tabs.get(i));
        let ma = ui::modals::draw_modals(
            ctx,
            &colors,
            &mut self.i18n,
            &mut self.config,
            &mut self.modal,
            &mut self.settings_section,
            &mut self.inputs,
            active_ref,
        );
        match ma {
            ui::modals::ModalAction::OpenPath(p) => self.open_pdf_path(&p),
            ui::modals::ModalAction::ReloadTabPath(p) => self.open_pdf_path(&p),
            ui::modals::ModalAction::SetTool(t) => self.tool = t,
            ui::modals::ModalAction::StartTour => {
                if !self.showing_home && self.active_tab_idx.is_some() {
                    self.walkthrough_open = true;
                    self.walkthrough_step = 0;
                }
            }
            ui::modals::ModalAction::Status(s) => self.set_status(s),
            ui::modals::ModalAction::ThemeChanged => {
                theme::apply_egui_theme(ctx, self.config.theme_mode, self.config.palette);
            }
            ui::modals::ModalAction::None => {}
        }

        // Walkthrough (triggers on first PDF open, single crisp Accent border!)
        if self.walkthrough_open && !self.showing_home {
            let done = ui::viewport::draw_walkthrough(
                ctx,
                &colors,
                &self.i18n,
                &mut self.walkthrough_step,
                [
                    (top.tabs_rect, "Tabs & Window Bar", "Switch between open PDF tabs or open new files via dialog / drag & drop."),
                    (top.ribbon_rect, "Action Ribbon", "Edit (Word-style), Tools, Compare, AES-256 Lock, OCR, Watermark, Header/Footer & Search."),
                    (sidebar_rect, "Preview & Outline", "Jump or drag-reorder pages. Toggle anytime with Ctrl+B."),
                    (vp_out.left_rail_rect, "Quick Annotation Tools", "Highlight (3 modes), Freehand Pen, Note, Text Box, Redact, and Undo/Redo (Ctrl+Z/Y)."),
                    (vp_out.right_rail_rect, "View & Zoom Controls", "Book spread, Gapless comic mode, page jump, rotate, fit width & vertical zoom slider (50%–200%)."),
                ],
            );
            if done {
                self.walkthrough_open = false;
                self.config.walkthrough_done = true;
                self.config.save();
            }
        }

        // Toast Status Banner
        if let Some((msg, at)) = &self.status {
            if at.elapsed().as_secs_f32() < 3.5 {
                egui::Area::new(egui::Id::new("pdfcake_toast"))
                    .order(egui::Order::Tooltip)
                    .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -18.0])
                    .show(ctx, |ui| {
                        egui::Frame::NONE
                            .fill(colors.panel)
                            .stroke(egui::Stroke::new(1.0_f32, colors.accent))
                            .inner_margin(egui::Margin::symmetric(14, 7))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(msg).color(colors.text).size(12.0));
                            });
                    });
            } else {
                self.status = None;
            }
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn try_forward_to_running_instance(paths: &[PathBuf]) -> bool {
    let Some(cfg_dir) = app_config_dir() else { return false };
    let port_file = cfg_dir.join("instance.port");
    let Ok(port_str) = std::fs::read_to_string(&port_file) else { return false };
    let Ok(port) = port_str.trim().parse::<u16>() else { return false };
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else { return false };
    for p in paths {
        let _ = writeln!(stream, "{}", p.to_string_lossy());
    }
    if paths.is_empty() {
        let _ = writeln!(stream, "__FOCUS__");
    }
    true
}

fn start_single_instance_listener(ctx_ready_rx: Receiver<PathBuf>) -> Receiver<PathBuf> {
    let _ = ctx_ready_rx;
    let (tx, rx) = mpsc::channel();
    if let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) {
        if let Ok(addr) = listener.local_addr() {
            if let Some(cfg_dir) = app_config_dir() {
                let _ = std::fs::create_dir_all(&cfg_dir);
                let _ = std::fs::write(cfg_dir.join("instance.port"), addr.port().to_string());
            }
        }
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let reader = BufReader::new(stream);
                for line in reader.lines().flatten() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && trimmed != "__FOCUS__" {
                        let _ = tx.send(PathBuf::from(trimmed));
                    }
                }
            }
        });
    }
    rx
}

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icons/128x128.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

fn main() -> eframe::Result<()> {
    let startup_paths: Vec<PathBuf> = std::env::args()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| pdf_ops::has_pdf_extension(p) && p.is_file())
        .collect();

    // Single-instance check: forward "Open With" PDFs to existing window & exit!
    if try_forward_to_running_instance(&startup_paths) {
        return Ok(());
    }

    let (_dummy_tx, dummy_rx) = mpsc::channel();
    let ipc_rx = start_single_instance_listener(dummy_rx);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("PDFCake")
        .with_maximized(true)
        .with_min_inner_size([860.0, 560.0]);
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "PDFCake",
        options,
        Box::new(move |cc| Ok(Box::new(PdfCakeApp::new(cc, startup_paths, ipc_rx)))),
    )
}
