use crate::i18n::I18n;
use crate::pdf_render::PdfRenderEngine;
use crate::state::{
    Annotation, AnnotationKind, HighlightSubMode, InteractiveWatermark, ModalInputs, PdfTab,
    ToolMode,
};
use crate::theme::ThemeColors;
use eframe::egui::{self, Color32, CornerRadius, RichText, Sense, Stroke, Vec2};

pub struct ViewportOutput {
    pub left_rail_rect: egui::Rect,
    pub right_rail_rect: egui::Rect,
    pub confirm_watermark: bool,
    pub pick_watermark_image: bool,
    pub status_msg: Option<String>,
}

impl Default for ViewportOutput {
    fn default() -> Self {
        Self {
            left_rail_rect: egui::Rect::NOTHING,
            right_rail_rect: egui::Rect::NOTHING,
            confirm_watermark: false,
            pick_watermark_image: false,
            status_msg: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_viewport(
    ctx: &egui::Context,
    c: &ThemeColors,
    i18n: &I18n,
    renderer: &mut PdfRenderEngine,
    tab: &mut PdfTab,
    tool: &mut ToolMode,
    hl_sub: &mut HighlightSubMode,
    hl_color: &mut [u8; 3],
    hl_thickness: &mut f32,
    pen_color: &mut [u8; 3],
    pen_thickness: &mut f32,
    hl_popup: &mut bool,
    pen_popup: &mut bool,
    book_view: &mut bool,
    gapless: &mut bool,
    watermark: &mut InteractiveWatermark,
    inputs: &mut ModalInputs,
    next_id: &mut u64,
    active_draw: &mut Option<(usize, Vec<[f32; 2]>)>,
    active_rect: &mut Option<(usize, [f32; 2], [f32; 2])>,
    dragging_ann: &mut Option<(u64, [f32; 2])>,
    inline_prompt_pos: &mut Option<(usize, [f32; 2], bool)>,
) -> ViewportOutput {
    let mut out = ViewportOutput::default();

    // Docked LEFT Quick-Tools Rail (NEVER overlaps PDF page!)
    egui::SidePanel::left("pdfcake_left_tools")
        .exact_width(48.0)
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(c.panel)
                .inner_margin(egui::Margin::symmetric(4, 8))
                .stroke(Stroke::new(1.0, c.border)),
        )
        .show(ctx, |ui| {
            out.left_rail_rect = ui.max_rect();
            ui.vertical_centered(|ui| {
                let tool_btn = |ui: &mut egui::Ui, icon: &str, tip: &str, active: bool| -> egui::Response {
                    ui.add_sized(
                        [36.0, 34.0],
                        egui::Button::new(RichText::new(icon).size(15.0).color(if active { c.accent_ink } else { c.text }))
                            .fill(if active { c.accent } else { Color32::TRANSPARENT })
                            .stroke(if active { Stroke::new(1.0, c.accent) } else { Stroke::NONE })
                            .corner_radius(CornerRadius::same(2)),
                    )
                    .on_hover_text(tip)
                };

                if tool_btn(ui, "↖", "Select / Move", *tool == ToolMode::Cursor).clicked() {
                    *tool = ToolMode::Cursor;
                    *hl_popup = false;
                    *pen_popup = false;
                }
                if tool_btn(ui, "🖍", "Highlight", *tool == ToolMode::Highlight).clicked() {
                    *tool = ToolMode::Highlight;
                    *hl_popup = !*hl_popup;
                    *pen_popup = false;
                }
                if tool_btn(ui, "✎", "Freehand Pen", *tool == ToolMode::Draw).clicked() {
                    *tool = ToolMode::Draw;
                    *pen_popup = !*pen_popup;
                    *hl_popup = false;
                }
                if tool_btn(ui, "▤", "Note", *tool == ToolMode::Note).clicked() {
                    *tool = ToolMode::Note;
                    *hl_popup = false;
                    *pen_popup = false;
                }
                if tool_btn(ui, "T", "Text Box", *tool == ToolMode::TextBox).clicked() {
                    *tool = ToolMode::TextBox;
                    *hl_popup = false;
                    *pen_popup = false;
                }
                if tool_btn(ui, "■", "Redact", *tool == ToolMode::Redact).clicked() {
                    *tool = ToolMode::Redact;
                    *hl_popup = false;
                    *pen_popup = false;
                }
                ui.separator();
                if ui
                    .add_sized(
                        [36.0, 30.0],
                        egui::Button::new(RichText::new("↶").size(15.0).color(c.text))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                    )
                    .on_hover_text(i18n.tr("undo"))
                    .clicked()
                {
                    tab.undo();
                }
                if ui
                    .add_sized(
                        [36.0, 30.0],
                        egui::Button::new(RichText::new("↷").size(15.0).color(c.text))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                    )
                    .on_hover_text(i18n.tr("redo"))
                    .clicked()
                {
                    tab.redo();
                }
            });
        });

    // Edge-style Highlighter Popup (Colors + Thickness + 3 Labeled Modes)
    if *hl_popup && *tool == ToolMode::Highlight {
        let pos = egui::pos2(out.left_rail_rect.right() + 6.0, out.left_rail_rect.top() + 44.0);
        egui::Area::new(egui::Id::new("hl_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(c.panel)
                    .stroke(Stroke::new(1.0, c.accent))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(210.0);
                        ui.label(RichText::new(i18n.tr("color")).size(11.0).strong());
                        ui.horizontal(|ui| {
                            for sw in [[255, 224, 102], [116, 224, 128], [100, 198, 255], [255, 146, 200], [255, 99, 99]] {
                                let col = Color32::from_rgb(sw[0], sw[1], sw[2]);
                                let selected = *hl_color == sw;
                                let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                                ui.painter().rect_filled(r, CornerRadius::same(2), col);
                                if selected {
                                    ui.painter().rect_stroke(r, CornerRadius::same(2), Stroke::new(2.0, c.text), egui::StrokeKind::Inside);
                                }
                                if resp.clicked() { *hl_color = sw; }
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new(i18n.tr("thickness")).size(11.0).strong());
                        ui.add(egui::Slider::new(hl_thickness, 4.0..=32.0));
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);
                        for (mode, icon, label) in [
                            (HighlightSubMode::TextSelect, "I", i18n.tr("hl_text")),
                            (HighlightSubMode::FreeCrop, "⬚", i18n.tr("hl_crop")),
                            (HighlightSubMode::FreehandPen, "〰", i18n.tr("hl_pen")),
                        ] {
                            let active = *hl_sub == mode;
                            if ui
                                .add_sized(
                                    [196.0, 26.0],
                                    egui::Button::new(RichText::new(format!("{icon}  {label}")).size(11.5).color(if active { c.accent_ink } else { c.text }))
                                        .fill(if active { c.accent } else { c.elevated })
                                        .corner_radius(CornerRadius::same(2)),
                                )
                                .clicked()
                            {
                                *hl_sub = mode;
                            }
                        }
                    });
            });
    }

    // Freehand Pen Popup (Color + Thickness)
    if *pen_popup && *tool == ToolMode::Draw {
        let pos = egui::pos2(out.left_rail_rect.right() + 6.0, out.left_rail_rect.top() + 80.0);
        egui::Area::new(egui::Id::new("pen_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(c.panel)
                    .stroke(Stroke::new(1.0, c.accent))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(200.0);
                        ui.label(RichText::new(i18n.tr("color")).size(11.0).strong());
                        ui.horizontal(|ui| {
                            for sw in [[186, 18, 0], [67, 151, 117], [67, 146, 241], [31, 36, 45], [245, 221, 144]] {
                                let col = Color32::from_rgb(sw[0], sw[1], sw[2]);
                                let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                                ui.painter().rect_filled(r, CornerRadius::same(2), col);
                                if *pen_color == sw {
                                    ui.painter().rect_stroke(r, CornerRadius::same(2), Stroke::new(2.0, c.accent), egui::StrokeKind::Inside);
                                }
                                if resp.clicked() { *pen_color = sw; }
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new(i18n.tr("thickness")).size(11.0).strong());
                        ui.add(egui::Slider::new(pen_thickness, 1.0..=14.0));
                    });
            });
    }

    // Docked RIGHT Utility Rail (NEVER overlaps PDF page, even on Fit Width!)
    egui::SidePanel::right("pdfcake_right_rail")
        .exact_width(54.0)
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(c.panel)
                .inner_margin(egui::Margin::symmetric(4, 8))
                .stroke(Stroke::new(1.0, c.border)),
        )
        .show(ctx, |ui| {
            out.right_rail_rect = ui.max_rect();
            ui.vertical_centered(|ui| {
                // Book view toggle
                if ui
                    .add_sized([38.0, 28.0], egui::Button::new(if *book_view { "🕮" } else { "▯" }).fill(if *book_view { c.accent_soft } else { Color32::TRANSPARENT }))
                    .on_hover_text(if *book_view { i18n.tr("single_page") } else { i18n.tr("book_spread") })
                    .clicked()
                {
                    *book_view = !*book_view;
                }
                // Gapless / Comic mode toggle
                if ui
                    .add_sized([38.0, 28.0], egui::Button::new("▤").fill(if *gapless { c.accent_soft } else { Color32::TRANSPARENT }))
                    .on_hover_text(i18n.tr("gapless"))
                    .clicked()
                {
                    *gapless = !*gapless;
                }
                ui.separator();

                // Page nav
                let mut page_num = tab.current_page + 1;
                if ui.add(egui::DragValue::new(&mut page_num).range(1..=tab.page_count.max(1))).changed() {
                    tab.current_page = (page_num - 1).min(tab.page_count.saturating_sub(1));
                }
                ui.label(RichText::new(format!("/ {}", tab.page_count)).size(10.0).color(c.text_muted));
                if ui.small_button("▲").clicked() && tab.current_page > 0 {
                    tab.current_page -= 1;
                }
                if ui.small_button("▼").clicked() && tab.current_page + 1 < tab.page_count {
                    tab.current_page += 1;
                }
                ui.separator();

                // Rotate current page
                if ui.small_button("↻").on_hover_text(i18n.tr("rotate")).clicked() {
                    if let Some(&src) = tab.page_order.get(tab.current_page) {
                        if let Some(r) = tab.rotation_by_page.get_mut(src) {
                            *r = (*r + 90) % 360;
                            tab.dirty = true;
                        }
                    }
                }
                // Fit Width (fits cleanly inside central panel, zero rail overlap!)
                if ui.small_button("⇔").on_hover_text(i18n.tr("fit_width")).clicked() {
                    tab.zoom = 1.0;
                    tab.zoom_text = "100".to_string();
                }

                ui.add_space(6.0);
                // Draggable Vertical Volume-style Zoom Slider (50% - 200%)!
                ui.add(
                    egui::Slider::new(&mut tab.zoom, 0.5..=2.0)
                        .vertical()
                        .show_value(false),
                );
                // Manual zoom text entry (allows overriding beyond 50–200% manually)
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut tab.zoom_text)
                            .desired_width(42.0)
                            .horizontal_align(egui::Align::Center),
                    )
                    .lost_focus()
                {
                    if let Ok(pct) = tab.zoom_text.trim().trim_end_matches('%').parse::<f32>() {
                        tab.zoom = (pct / 100.0).clamp(0.25, 4.0);
                    }
                }
                tab.zoom_text = format!("{:.0}%", tab.zoom * 100.0);
            });
        });

    // Central PDF Reading Area
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(c.canvas).inner_margin(egui::Margin::same(0)))
        .show(ctx, |ui| {
            // Interactive Watermark Control Strip
            if *tool == ToolMode::Watermark {
                watermark.active = true;
                egui::Frame::NONE
                    .fill(c.elevated)
                    .stroke(Stroke::new(1.0, c.accent))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("WATERMARK:").size(11.0).strong().color(c.accent));
                            ui.add(egui::TextEdit::singleline(&mut watermark.text).desired_width(140.0));
                            ui.label("Size:");
                            ui.add(egui::Slider::new(&mut watermark.scale, 0.3..=2.8));
                            ui.label("Opacity:");
                            ui.add(egui::Slider::new(&mut watermark.opacity, 0.08..=0.9));
                            ui.label("Angle:");
                            ui.add(egui::Slider::new(&mut watermark.angle, -90.0..=90.0));
                            ui.color_edit_button_srgb(&mut watermark.color);
                            if ui.button("Image...").clicked() {
                                out.pick_watermark_image = true;
                            }
                            if ui.add(egui::Button::new(RichText::new(i18n.tr("confirm")).color(c.accent_ink)).fill(c.accent)).clicked() {
                                out.confirm_watermark = true;
                            }
                            if ui.button(i18n.tr("cancel")).clicked() {
                                watermark.active = false;
                                *tool = ToolMode::Cursor;
                            }
                        });
                    });
            }

            // Ctrl + Mouse Wheel zoom
            let wheel_zoom = ui.input(|i| {
                if i.modifiers.ctrl || i.modifiers.command {
                    i.smooth_scroll_delta.y
                } else {
                    0.0
                }
            });
            if wheel_zoom.abs() > 0.1 {
                tab.zoom = (tab.zoom + wheel_zoom * 0.0025).clamp(0.5, 2.0);
                tab.zoom_text = format!("{:.0}%", tab.zoom * 100.0);
            }

            let avail_w = ui.available_width().max(240.0);
            let gap = if *gapless { 0.0 } else { 18.0 };

            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    if !*gapless {
                        ui.add_space(16.0);
                    }
                    let page_base_w = ((avail_w - 48.0).min(820.0) * tab.zoom).max(200.0);
                    let target_px = (page_base_w * ctx.pixels_per_point()).clamp(180.0, 2600.0) as u32;

                    let display_indices: Vec<usize> = if *book_view {
                        let start = (tab.current_page / 2) * 2;
                        (start..(start + 2).min(tab.page_order.len())).collect()
                    } else {
                        vec![tab.current_page.min(tab.page_order.len().saturating_sub(1))]
                    };

                    if *book_view {
                        ui.horizontal(|ui| {
                            let pair_w = page_base_w * 0.49;
                            let pair_px = (pair_w * ctx.pixels_per_point()).clamp(160.0, 2200.0) as u32;
                            let total_w = pair_w * display_indices.len() as f32 + gap * (display_indices.len().saturating_sub(1) as f32);
                            ui.add_space(((avail_w - total_w) * 0.5).max(8.0));
                            for d_idx in display_indices {
                                draw_single_page(
                                    ui, ctx, c, renderer, tab, d_idx, pair_w, pair_px,
                                    *tool, *hl_sub, *hl_color, *hl_thickness, *pen_color, *pen_thickness,
                                    watermark, inputs, next_id, active_draw, active_rect, dragging_ann, inline_prompt_pos,
                                );
                                if !*gapless { ui.add_space(gap); }
                            }
                        });
                    } else {
                        for d_idx in display_indices {
                            draw_single_page(
                                ui, ctx, c, renderer, tab, d_idx, page_base_w, target_px,
                                *tool, *hl_sub, *hl_color, *hl_thickness, *pen_color, *pen_thickness,
                                watermark, inputs, next_id, active_draw, active_rect, dragging_ann, inline_prompt_pos,
                            );
                        }
                    }

                    if !*gapless {
                        ui.add_space(24.0);
                    }
                });
            });
        });

    // Inline Note / TextBox input popup
    if let Some((page_idx, norm_pos, is_note)) = inline_prompt_pos.clone() {
        egui::Window::new(if is_note { "Add Note" } else { "Add Text Box" })
            .collapsible(false)
            .resizable(false)
            .default_width(280.0)
            .show(ctx, |ui| {
                let buf = if is_note { &mut inputs.note_draft } else { &mut inputs.text_draft };
                ui.text_edit_multiline(buf);
                ui.horizontal(|ui| {
                    if ui.button(i18n.tr("confirm")).clicked() {
                        let txt = buf.trim().to_string();
                        if !txt.is_empty() {
                            tab.push_undo();
                            let id = *next_id;
                            *next_id += 1;
                            tab.annotations.push(Annotation {
                                id,
                                page: page_idx,
                                x: norm_pos[0],
                                y: norm_pos[1],
                                color: [inputs.edit_color[0], inputs.edit_color[1], inputs.edit_color[2], 255],
                                thickness: 2.0,
                                kind: if is_note {
                                    AnnotationKind::Note { text: txt }
                                } else {
                                    AnnotationKind::TextBox {
                                        text: txt,
                                        font_size: inputs.edit_font_size,
                                        bold: inputs.edit_bold,
                                    }
                                },
                            });
                            buf.clear();
                        }
                        *inline_prompt_pos = None;
                    }
                    if ui.button(i18n.tr("cancel")).clicked() {
                        *inline_prompt_pos = None;
                    }
                });
            });
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn draw_single_page(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    c: &ThemeColors,
    renderer: &mut PdfRenderEngine,
    tab: &mut PdfTab,
    display_idx: usize,
    draw_w: f32,
    render_px: u32,
    tool: ToolMode,
    hl_sub: HighlightSubMode,
    hl_color: [u8; 3],
    hl_thickness: f32,
    pen_color: [u8; 3],
    pen_thickness: f32,
    watermark: &mut InteractiveWatermark,
    _inputs: &ModalInputs,
    next_id: &mut u64,
    active_draw: &mut Option<(usize, Vec<[f32; 2]>)>,
    active_rect: &mut Option<(usize, [f32; 2], [f32; 2])>,
    dragging_ann: &mut Option<(u64, [f32; 2])>,
    inline_prompt_pos: &mut Option<(usize, [f32; 2], bool)>,
) {
    let Some(&src_page) = tab.page_order.get(display_idx) else { return };
    let rot = tab.rotation_by_page.get(src_page).copied().unwrap_or(0);
    let tex_opt = renderer.render_page_texture(
        ctx,
        tab.id,
        &tab.bytes,
        tab.password.as_deref(),
        src_page,
        render_px,
        rot,
    );

    let aspect = tex_opt
        .as_ref()
        .map(|t| t.size_vec2().y / t.size_vec2().x.max(1.0))
        .unwrap_or(1.414);
    let page_size = Vec2::new(draw_w, draw_w * aspect);
    let (rect, resp) = ui.allocate_exact_size(page_size, Sense::click_and_drag());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
    if let Some(tex) = tex_opt {
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0, c.border), egui::StrokeKind::Inside);

    // Highlight search hits on this page!
    for (hi, hit) in tab.search_hits.iter().enumerate() {
        if hit.page == src_page {
            let hr = egui::Rect::from_min_max(
                egui::pos2(rect.left() + hit.rect[0] * rect.width(), rect.top() + hit.rect[1] * rect.height()),
                egui::pos2(rect.left() + hit.rect[2] * rect.width(), rect.top() + hit.rect[3] * rect.height()),
            );
            let is_active = hi == tab.active_hit_idx;
            painter.rect_filled(
                hr,
                CornerRadius::ZERO,
                if is_active {
                    Color32::from_rgba_unmultiplied(c.accent.r(), c.accent.g(), c.accent.b(), 110)
                } else {
                    Color32::from_rgba_unmultiplied(255, 224, 102, 95)
                },
            );
            if is_active {
                painter.rect_stroke(hr, CornerRadius::ZERO, Stroke::new(1.5, c.accent), egui::StrokeKind::Inside);
            }
        }
    }

    // Draw existing annotations
    for ann in tab.annotations.iter().filter(|a| a.page == src_page) {
        let px = rect.left() + ann.x * rect.width();
        let py = rect.top() + ann.y * rect.height();
        let col = ann.color32();
        let is_sel = tab.selected_ann_id == Some(ann.id);
        match &ann.kind {
            AnnotationKind::HighlightRect { w, h } => {
                let r = egui::Rect::from_min_size(egui::pos2(px, py), Vec2::new(*w * rect.width(), *h * rect.height()));
                painter.rect_filled(r, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 95));
                if is_sel { painter.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.5, c.accent), egui::StrokeKind::Inside); }
            }
            AnnotationKind::RedactRect { w, h } => {
                let r = egui::Rect::from_min_size(egui::pos2(px, py), Vec2::new(*w * rect.width(), *h * rect.height()));
                painter.rect_filled(r, CornerRadius::ZERO, Color32::BLACK);
            }
            AnnotationKind::Freehand { points } => {
                if points.len() >= 2 {
                    let pts: Vec<egui::Pos2> = points.iter().map(|p| egui::pos2(rect.left() + p[0] * rect.width(), rect.top() + p[1] * rect.height())).collect();
                    painter.add(egui::Shape::line(pts, Stroke::new(ann.thickness, col)));
                }
            }
            AnnotationKind::Note { text } => {
                let badge = egui::Rect::from_center_size(egui::pos2(px, py), Vec2::splat(20.0));
                painter.rect_filled(badge, CornerRadius::same(2), Color32::from_rgb(245, 210, 88));
                painter.rect_stroke(badge, CornerRadius::same(2), Stroke::new(1.0, Color32::from_rgb(130, 95, 10)), egui::StrokeKind::Inside);
                painter.text(badge.center(), egui::Align2::CENTER_CENTER, "N", egui::FontId::proportional(11.0), Color32::BLACK);
                let _ = text;
            }
            AnnotationKind::TextBox { text, font_size, .. } => {
                painter.text(egui::pos2(px, py), egui::Align2::LEFT_TOP, text, egui::FontId::proportional(*font_size), col);
            }
        }
    }

    // Draw interactive draggable watermark preview
    if watermark.active && !watermark.text.trim().is_empty() {
        let wp = egui::pos2(rect.left() + watermark.x * rect.width(), rect.top() + watermark.y * rect.height());
        let wcol = Color32::from_rgba_unmultiplied(watermark.color[0], watermark.color[1], watermark.color[2], (watermark.opacity * 255.0) as u8);
        painter.text(
            wp,
            egui::Align2::CENTER_CENTER,
            &watermark.text,
            egui::FontId::proportional((38.0 * watermark.scale).clamp(12.0, 110.0)),
            wcol,
        );
        let box_r = egui::Rect::from_center_size(wp, Vec2::new(140.0 * watermark.scale, 46.0 * watermark.scale));
        painter.rect_stroke(box_r, CornerRadius::ZERO, Stroke::new(1.5, c.accent), egui::StrokeKind::Inside);
    }

    // Pointer interaction for moving items, dragging watermark, drawing & highlighting
    if let Some(pointer_pos) = resp.interact_pointer_pos() {
        let nx = ((pointer_pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let ny = ((pointer_pos.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);

        match tool {
            ToolMode::Watermark => {
                if resp.dragged() {
                    watermark.x = nx;
                    watermark.y = ny;
                }
            }
            ToolMode::Cursor => {
                if resp.drag_started() {
                    if let Some(found) = tab.annotations.iter().rev().find(|a| {
                        a.page == src_page && (a.x - nx).abs() < 0.06 && (a.y - ny).abs() < 0.06
                    }) {
                        let id = found.id;
                        tab.selected_ann_id = Some(id);
                        *dragging_ann = Some((id, [nx - found.x, ny - found.y]));
                        tab.push_undo();
                    }
                }
                if resp.dragged() {
                    if let Some((id, offset)) = *dragging_ann {
                        if let Some(ann) = tab.annotations.iter_mut().find(|a| a.id == id) {
                            let dx = (nx - offset[0]) - ann.x;
                            let dy = (ny - offset[1]) - ann.y;
                            ann.x = (ann.x + dx).clamp(0.0, 0.98);
                            ann.y = (ann.y + dy).clamp(0.0, 0.98);
                            if let AnnotationKind::Freehand { points } = &mut ann.kind {
                                for pt in points.iter_mut() {
                                    pt[0] = (pt[0] + dx).clamp(0.0, 1.0);
                                    pt[1] = (pt[1] + dy).clamp(0.0, 1.0);
                                }
                            }
                        }
                    }
                }
                if resp.drag_stopped() {
                    *dragging_ann = None;
                }
            }
            ToolMode::Draw => {
                if resp.drag_started() {
                    *active_draw = Some((src_page, vec![[nx, ny]]));
                } else if resp.dragged() {
                    if let Some((p, pts)) = active_draw {
                        if *p == src_page { pts.push([nx, ny]); }
                    }
                }
            }
            ToolMode::Highlight => {
                if hl_sub == HighlightSubMode::FreehandPen {
                    if resp.drag_started() {
                        *active_draw = Some((src_page, vec![[nx, ny]]));
                    } else if resp.dragged() {
                        if let Some((p, pts)) = active_draw {
                            if *p == src_page { pts.push([nx, ny]); }
                        }
                    }
                } else if resp.drag_started() {
                    *active_rect = Some((src_page, [nx, ny], [nx, ny]));
                } else if resp.dragged() {
                    if let Some((p, _, end)) = active_rect {
                        if *p == src_page { *end = [nx, ny]; }
                    }
                }
            }
            ToolMode::Redact => {
                if resp.drag_started() {
                    *active_rect = Some((src_page, [nx, ny], [nx, ny]));
                } else if resp.dragged() {
                    if let Some((p, _, end)) = active_rect {
                        if *p == src_page { *end = [nx, ny]; }
                    }
                }
            }
            ToolMode::Note | ToolMode::TextBox => {
                if resp.clicked() {
                    *inline_prompt_pos = Some((src_page, [nx, ny], tool == ToolMode::Note));
                }
            }
        }
    }

    // Commit drafts on release
    if resp.drag_stopped() {
        if let Some((p, pts)) = active_draw.take() {
            if pts.len() >= 2 {
                tab.push_undo();
                let id = *next_id; *next_id += 1;
                let (col, thick) = if tool == ToolMode::Highlight {
                    ([hl_color[0], hl_color[1], hl_color[2], 105], hl_thickness)
                } else {
                    ([pen_color[0], pen_color[1], pen_color[2], 255], pen_thickness)
                };
                tab.annotations.push(Annotation {
                    id, page: p, x: pts[0][0], y: pts[0][1], color: col, thickness: thick,
                    kind: AnnotationKind::Freehand { points: pts },
                });
            }
        }
        if let Some((p, st, en)) = active_rect.take() {
            let x = st[0].min(en[0]);
            let y = st[1].min(en[1]);
            let w = (en[0] - st[0]).abs().max(0.015);
            let h = (en[1] - st[1]).abs().max(if tool == ToolMode::Highlight && hl_sub == HighlightSubMode::TextSelect { 0.024 } else { 0.018 });
            tab.push_undo();
            let id = *next_id; *next_id += 1;
            let (col, kind) = if tool == ToolMode::Redact {
                ([0, 0, 0, 255], AnnotationKind::RedactRect { w, h })
            } else {
                ([hl_color[0], hl_color[1], hl_color[2], 110], AnnotationKind::HighlightRect { w, h })
            };
            tab.annotations.push(Annotation { id, page: p, x, y, color: col, thickness: hl_thickness, kind });
        }
    }

    // Render live drafts
    if let Some((p, pts)) = active_draw {
        if *p == src_page && pts.len() >= 2 {
            let col = if tool == ToolMode::Highlight {
                Color32::from_rgba_unmultiplied(hl_color[0], hl_color[1], hl_color[2], 110)
            } else {
                Color32::from_rgb(pen_color[0], pen_color[1], pen_color[2])
            };
            let screen_pts: Vec<egui::Pos2> = pts.iter().map(|pt| egui::pos2(rect.left() + pt[0] * rect.width(), rect.top() + pt[1] * rect.height())).collect();
            painter.add(egui::Shape::line(screen_pts, Stroke::new(if tool == ToolMode::Highlight { hl_thickness } else { pen_thickness }, col)));
        }
    }
    if let Some((p, st, en)) = active_rect {
        if *p == src_page {
            let r = egui::Rect::from_two_pos(
                egui::pos2(rect.left() + st[0] * rect.width(), rect.top() + st[1] * rect.height()),
                egui::pos2(rect.left() + en[0] * rect.width(), rect.top() + en[1] * rect.height()),
            );
            let fill = if tool == ToolMode::Redact {
                Color32::from_rgba_unmultiplied(0, 0, 0, 180)
            } else {
                Color32::from_rgba_unmultiplied(hl_color[0], hl_color[1], hl_color[2], 95)
            };
            painter.rect_filled(r, CornerRadius::ZERO, fill);
        }
    }
}

/// Renders the Walkthrough overlay with ONLY a single crisp Accent border (zero double white outline!)
pub fn draw_walkthrough(
    ctx: &egui::Context,
    c: &ThemeColors,
    i18n: &I18n,
    step: &mut usize,
    targets: [(egui::Rect, &str, &str); 5],
) -> bool {
    let idx = (*step).min(targets.len() - 1);
    let (target_rect, title, body) = targets[idx];
    let mut finished = false;

    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("walkthrough_outline")));
    if target_rect != egui::Rect::NOTHING && target_rect.width() > 4.0 && target_rect.height() > 4.0 {
        // EXACT single Accent border hugging target region — no double white outline!
        painter.rect_stroke(
            target_rect,
            CornerRadius::ZERO,
            Stroke::new(3.0, c.accent),
            egui::StrokeKind::Outside,
        );
    }

    let screen = ctx.screen_rect();
    let card_pos = if target_rect != egui::Rect::NOTHING {
        egui::pos2(
            target_rect.left().clamp(16.0, (screen.right() - 340.0).max(16.0)),
            if target_rect.bottom() + 180.0 < screen.bottom() {
                target_rect.bottom() + 12.0
            } else {
                (target_rect.top() - 155.0).max(16.0)
            },
        )
    } else {
        egui::pos2(screen.center().x - 160.0, screen.center().y - 70.0)
    };

    egui::Area::new(egui::Id::new("walkthrough_card"))
        .order(egui::Order::Tooltip)
        .fixed_pos(card_pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(c.panel)
                .stroke(Stroke::new(2.0, c.accent))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(310.0);
                    ui.label(RichText::new(format!("{} / {}", idx + 1, targets.len())).size(10.5).strong().color(c.accent));
                    ui.label(RichText::new(title).size(14.0).strong().color(c.text));
                    ui.add_space(4.0);
                    ui.label(RichText::new(body).size(12.0).color(c.text_muted));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button(i18n.tr("tour_skip")).clicked() {
                            finished = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if idx + 1 < targets.len() {
                                if ui.add(egui::Button::new(RichText::new(i18n.tr("tour_next")).color(c.accent_ink)).fill(c.accent)).clicked() {
                                    *step += 1;
                                }
                            } else if ui.add(egui::Button::new(RichText::new(i18n.tr("tour_finish")).color(c.accent_ink)).fill(c.accent)).clicked() {
                                finished = true;
                            }
                            if idx > 0 && ui.button(i18n.tr("tour_back")).clicked() {
                                *step -= 1;
                            }
                        });
                    });
                });
        });

    finished
}
