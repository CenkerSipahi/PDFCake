use crate::i18n::I18n;
use crate::state::{ActiveModal, ModalInputs, PdfTab, ToolMode};
use crate::theme::ThemeColors;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Stroke, Vec2};

pub struct TopbarOutput {
    pub open_dialog: bool,
    pub go_home: bool,
    pub select_tab: Option<usize>,
    pub close_tab: Option<usize>,
    pub save: bool,
    pub save_as: bool,
    pub toggle_edit_ribbon: bool,
    pub toggle_sidebar: bool,
    pub open_modal: Option<ActiveModal>,
    pub set_tool: Option<ToolMode>,
    pub undo: bool,
    pub redo: bool,
    pub run_search: bool,
    pub jump_hit: Option<usize>,
    pub start_tour: bool,
    pub tabs_rect: egui::Rect,
    pub ribbon_rect: egui::Rect,
    pub search_rect: egui::Rect,
}

impl Default for TopbarOutput {
    fn default() -> Self {
        Self {
            open_dialog: false,
            go_home: false,
            select_tab: None,
            close_tab: None,
            save: false,
            save_as: false,
            toggle_edit_ribbon: false,
            toggle_sidebar: false,
            open_modal: None,
            set_tool: None,
            undo: false,
            redo: false,
            run_search: false,
            jump_hit: None,
            start_tour: false,
            tabs_rect: egui::Rect::NOTHING,
            ribbon_rect: egui::Rect::NOTHING,
            search_rect: egui::Rect::NOTHING,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_topbar(
    ctx: &egui::Context,
    c: &ThemeColors,
    i18n: &I18n,
    tabs: &mut [PdfTab],
    active_tab_idx: Option<usize>,
    showing_home: bool,
    edit_ribbon_open: bool,
    sidebar_open: bool,
    inputs: &mut ModalInputs,
    search_focus_req: &mut bool,
) -> TopbarOutput {
    let mut out = TopbarOutput::default();
    let has_doc = !showing_home && active_tab_idx.is_some();

    // Row 1: Titlebar Chrome + Menu + Home + Tabs + Settings
    let row1 = egui::TopBottomPanel::top("pdfcake_titlebar")
        .exact_height(38.0)
        .frame(
            egui::Frame::NONE
                .fill(c.chrome)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .stroke(Stroke::new(1.0, c.border)),
        )
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                // Menu dropdown
                ui.menu_button(RichText::new(format!("☰ {}", i18n.tr("menu"))).color(c.text), |ui| {
                    ui.set_min_width(190.0);
                    if ui.button(format!("{}  (Ctrl+O)", i18n.tr("open"))).clicked() {
                        out.open_dialog = true;
                        ui.close_menu();
                    }
                    if ui.button(i18n.tr("home")).clicked() {
                        out.go_home = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add_enabled(has_doc, egui::Button::new(format!("{}  (Ctrl+S)", i18n.tr("save")))).clicked() {
                        out.save = true;
                        ui.close_menu();
                    }
                    if ui.add_enabled(has_doc, egui::Button::new(i18n.tr("save_as"))).clicked() {
                        out.save_as = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(i18n.tr("tools")).clicked() {
                        out.open_modal = Some(ActiveModal::Tools);
                        ui.close_menu();
                    }
                    if ui.add_enabled(has_doc, egui::Button::new(i18n.tr("compare"))).clicked() {
                        out.open_modal = Some(ActiveModal::Compare);
                        ui.close_menu();
                    }
                    if ui.add_enabled(has_doc, egui::Button::new(i18n.tr("encrypt"))).clicked() {
                        out.open_modal = Some(ActiveModal::Protect);
                        ui.close_menu();
                    }
                    if ui.add_enabled(has_doc, egui::Button::new(i18n.tr("ocr"))).clicked() {
                        out.open_modal = Some(ActiveModal::Ocr);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(i18n.tr("guided_tour")).clicked() {
                        out.start_tour = true;
                        ui.close_menu();
                    }
                    if ui.button(i18n.tr("settings")).clicked() {
                        out.open_modal = Some(ActiveModal::Settings);
                        ui.close_menu();
                    }
                });

                // Home button
                if ui
                    .add(
                        egui::Button::new(RichText::new("⌂").size(15.0).color(if showing_home { c.accent } else { c.text }))
                            .fill(if showing_home { c.elevated } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(2)),
                    )
                    .on_hover_text(i18n.tr("home"))
                    .clicked()
                {
                    out.go_home = true;
                }

                // Compact logo icon
                ui.add(
                    egui::Image::new(egui::include_image!("../../public/brand/logo-mark.svg"))
                        .fit_to_exact_size(Vec2::splat(18.0)),
                );

                // Tabs area
                let tabs_start = ui.cursor().min;
                ui.horizontal(|ui| {
                    for (idx, tab) in tabs.iter().enumerate() {
                        let is_active = !showing_home && active_tab_idx == Some(idx);
                        let label = format!(
                            "{}{}",
                            if tab.title.chars().count() > 22 {
                                format!("{}…", tab.title.chars().take(21).collect::<String>())
                            } else {
                                tab.title.clone()
                            },
                            if tab.dirty { " •" } else { "" }
                        );
                        let btn = egui::Button::new(RichText::new(label).size(12.0).color(if is_active { c.text } else { c.text_muted }))
                            .fill(if is_active { c.panel } else { Color32::TRANSPARENT })
                            .stroke(if is_active { Stroke::new(1.0, c.accent) } else { Stroke::new(1.0, c.border) })
                            .corner_radius(CornerRadius::ZERO);
                        if ui.add(btn).clicked() {
                            out.select_tab = Some(idx);
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("×").size(12.0).color(c.text_muted))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            out.close_tab = Some(idx);
                        }
                        ui.add_space(2.0);
                    }

                    if ui
                        .add(
                            egui::Button::new(RichText::new(format!("+ {}", i18n.tr("open"))).size(11.5).color(c.text))
                                .fill(c.elevated)
                                .stroke(Stroke::new(1.0, c.border))
                                .corner_radius(CornerRadius::same(2)),
                        )
                        .clicked()
                    {
                        out.open_dialog = true;
                    }
                });
                let tabs_end = ui.cursor().min;
                out.tabs_rect = egui::Rect::from_min_max(
                    egui::pos2(tabs_start.x, ui.max_rect().top() + 2.0),
                    egui::pos2(tabs_end.x.max(tabs_start.x + 120.0), ui.max_rect().bottom() - 2.0),
                );

                // Right side: Settings only (zero duplicate buttons)
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("⚙").size(14.0).color(c.text))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .on_hover_text(i18n.tr("settings"))
                        .clicked()
                    {
                        out.open_modal = Some(ActiveModal::Settings);
                    }
                });
            });
        });
    let _ = row1;

    // Row 2: Action Ribbon — HIDDEN on Home screen, visible ONLY when a PDF is open!
    if has_doc {
        let ribbon = egui::TopBottomPanel::top("pdfcake_ribbon")
            .exact_height(38.0)
            .frame(
                egui::Frame::NONE
                    .fill(c.panel)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .stroke(Stroke::new(1.0, c.border)),
            )
            .show(ctx, |ui| {
                out.ribbon_rect = ui.max_rect();
                ui.horizontal_centered(|ui| {
                    // Left-aligned Ctrl+B Sidebar Toggle!
                    if ui
                        .add(
                            egui::Button::new(RichText::new("◧").size(14.0).color(if sidebar_open { c.accent } else { c.text }))
                                .fill(if sidebar_open { c.accent_soft } else { Color32::TRANSPARENT })
                                .stroke(Stroke::new(1.0, if sidebar_open { c.accent } else { c.border }))
                                .corner_radius(CornerRadius::same(2)),
                        )
                        .on_hover_text(format!("{} (Ctrl+B)", i18n.tr("preview")))
                        .clicked()
                    {
                        out.toggle_sidebar = true;
                    }
                    ui.separator();

                    let nav_btn = |ui: &mut egui::Ui, label: &str, active: bool| -> bool {
                        ui.add(
                            egui::Button::new(RichText::new(label).size(12.0).color(if active { c.accent_ink } else { c.text }))
                                .fill(if active { c.accent } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(2)),
                        )
                        .clicked()
                    };

                    if nav_btn(ui, i18n.tr("edit"), edit_ribbon_open) {
                        out.toggle_edit_ribbon = true;
                    }
                    if nav_btn(ui, i18n.tr("tools"), false) {
                        out.open_modal = Some(ActiveModal::Tools);
                    }
                    if nav_btn(ui, i18n.tr("compare"), false) {
                        out.open_modal = Some(ActiveModal::Compare);
                    }
                    if nav_btn(ui, i18n.tr("encrypt"), false) {
                        out.open_modal = Some(ActiveModal::Protect);
                    }
                    if nav_btn(ui, i18n.tr("ocr"), false) {
                        out.open_modal = Some(ActiveModal::Ocr);
                    }
                    if nav_btn(ui, i18n.tr("watermark"), false) {
                        out.set_tool = Some(ToolMode::Watermark);
                    }
                    if nav_btn(ui, i18n.tr("header_footer"), false) {
                        out.open_modal = Some(ActiveModal::HeaderFooter);
                    }
                    if nav_btn(ui, i18n.tr("metadata"), false) {
                        out.open_modal = Some(ActiveModal::Metadata);
                    }

                    // Right side: Separate Find Text (Ctrl+F), Find Tools (Ctrl+T), Save
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(i18n.tr("save")).size(12.0).color(c.accent_ink).strong())
                                    .fill(c.accent)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(2)),
                            )
                            .on_hover_text("Ctrl+S")
                            .clicked()
                        {
                            out.save = true;
                        }

                        if ui
                            .add(
                                egui::Button::new(RichText::new("🔧 Ctrl+T").size(11.0).color(c.text))
                                    .fill(c.elevated)
                                    .stroke(Stroke::new(1.0, c.border))
                                    .corner_radius(CornerRadius::same(2)),
                            )
                            .on_hover_text(i18n.tr("find_tools"))
                            .clicked()
                        {
                            out.open_modal = Some(ActiveModal::ToolFinder);
                        }

                        // Dedicated Find Text box (Ctrl+F)
                        if let Some(tidx) = active_tab_idx {
                            let tab = &mut tabs[tidx];
                            let sr = ui.add(
                                egui::TextEdit::singleline(&mut tab.search_query)
                                    .desired_width(175.0)
                                    .hint_text(i18n.tr("find_text")),
                            );
                            out.search_rect = sr.rect;
                            if *search_focus_req {
                                sr.request_focus();
                                *search_focus_req = false;
                            }
                            if sr.changed() || (sr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                                out.run_search = true;
                            }
                            if !tab.search_hits.is_empty() {
                                ui.label(
                                    RichText::new(format!("{}/{}", tab.active_hit_idx + 1, tab.search_hits.len()))
                                        .size(11.0)
                                        .color(c.accent),
                                );
                            }
                        }
                    });
                });
            });
        let _ = ribbon;

        // Word-style Edit Sub-Ribbon when Edit mode is toggled!
        if edit_ribbon_open {
            egui::TopBottomPanel::top("pdfcake_edit_ribbon")
                .exact_height(38.0)
                .frame(
                    egui::Frame::NONE
                        .fill(c.elevated)
                        .inner_margin(egui::Margin::symmetric(10, 4))
                        .stroke(Stroke::new(1.0, c.border)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new("WORD EDIT:").size(10.5).strong().color(c.accent));
                        if ui.button(i18n.tr("undo")).clicked() {
                            out.undo = true;
                        }
                        if ui.button(i18n.tr("redo")).clicked() {
                            out.redo = true;
                        }
                        ui.separator();
                        ui.label("Pt:");
                        ui.add(egui::DragValue::new(&mut inputs.edit_font_size).range(8.0..=72.0).speed(0.5));
                        let bold_btn = egui::Button::new(RichText::new("B").strong().color(if inputs.edit_bold { c.accent_ink } else { c.text }))
                            .fill(if inputs.edit_bold { c.accent } else { c.panel });
                        if ui.add(bold_btn).clicked() {
                            inputs.edit_bold = !inputs.edit_bold;
                        }
                        ui.color_edit_button_srgb(&mut inputs.edit_color);
                        ui.separator();
                        if ui.button("T + Text Box").clicked() {
                            out.set_tool = Some(ToolMode::TextBox);
                        }
                        if ui.button(format!("✦ {}", i18n.tr("watermark"))).clicked() {
                            out.set_tool = Some(ToolMode::Watermark);
                        }
                        if ui.button(i18n.tr("header_footer")).clicked() {
                            out.open_modal = Some(ActiveModal::HeaderFooter);
                        }
                        if ui.button("■ Redact").clicked() {
                            out.set_tool = Some(ToolMode::Redact);
                        }
                    });
                });
        }

        // Dropdown Search Matches List right below search box!
        if let Some(tidx) = active_tab_idx {
            let tab = &tabs[tidx];
            if !tab.search_query.trim().is_empty() && !tab.search_hits.is_empty() && out.search_rect != egui::Rect::NOTHING {
                let area_pos = egui::pos2(out.search_rect.left() - 60.0, out.search_rect.bottom() + 4.0);
                egui::Area::new(egui::Id::new("search_hits_dropdown"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(area_pos)
                    .show(ctx, |ui| {
                        egui::Frame::NONE
                            .fill(c.panel)
                            .stroke(Stroke::new(1.0, c.accent))
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.set_width(290.0);
                                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                                    for (hi, hit) in tab.search_hits.iter().take(40).enumerate() {
                                        let selected = hi == tab.active_hit_idx;
                                        let label = format!("P{}: {}", hit.page + 1, hit.snippet);
                                        if ui
                                            .add(
                                                egui::Button::new(RichText::new(label).size(11.0).color(if selected { c.accent_ink } else { c.text }))
                                                    .fill(if selected { c.accent } else { c.elevated })
                                                    .min_size(Vec2::new(270.0, 24.0))
                                                    .corner_radius(CornerRadius::same(2)),
                                            )
                                            .clicked()
                                        {
                                            out.jump_hit = Some(hi);
                                        }
                                    }
                                });
                            });
                    });
            }
        }
    }

    out
}
