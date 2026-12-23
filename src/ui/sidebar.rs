use crate::i18n::I18n;
use crate::pdf_render::PdfRenderEngine;
use crate::state::PdfTab;
use crate::theme::ThemeColors;
use eframe::egui::{self, Color32, CornerRadius, RichText, Sense, Stroke, Vec2};

pub struct SidebarOutput {
    pub jump_page: Option<usize>,
    pub reorder: Option<(usize, usize)>,
    pub panel_rect: egui::Rect,
}

pub fn draw_sidebar(
    ctx: &egui::Context,
    c: &ThemeColors,
    i18n: &I18n,
    renderer: &mut PdfRenderEngine,
    tab: &PdfTab,
    show_outline: &mut bool,
    drag_source: &mut Option<usize>,
) -> SidebarOutput {
    let mut out = SidebarOutput {
        jump_page: None,
        reorder: None,
        panel_rect: egui::Rect::NOTHING,
    };

    egui::SidePanel::left("pdfcake_sidebar")
        .exact_width(196.0)
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(c.panel)
                .inner_margin(8.0)
                .stroke(Stroke::new(1.0, c.border)),
        )
        .show(ctx, |ui| {
            out.panel_rect = ui.max_rect();

            // Two tabs: "Önizleme" (Preview) and "İçindekiler" (Outline) — no broken hint text!
            ui.horizontal(|ui| {
                if ui
                    .add_sized(
                        [86.0, 26.0],
                        egui::Button::new(RichText::new(i18n.tr("preview")).size(11.5).color(if !*show_outline { c.accent_ink } else { c.text }))
                            .fill(if !*show_outline { c.accent } else { c.elevated })
                            .corner_radius(CornerRadius::same(2)),
                    )
                    .clicked()
                {
                    *show_outline = false;
                }
                if ui
                    .add_sized(
                        [86.0, 26.0],
                        egui::Button::new(RichText::new(i18n.tr("outline")).size(11.5).color(if *show_outline { c.accent_ink } else { c.text }))
                            .fill(if *show_outline { c.accent } else { c.elevated })
                            .corner_radius(CornerRadius::same(2)),
                    )
                    .clicked()
                {
                    *show_outline = true;
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                if *show_outline {
                    if tab.outline.is_empty() {
                        ui.label(RichText::new("—").color(c.text_muted));
                    } else {
                        for (title, p) in &tab.outline {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(title).size(11.5).color(c.text))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                out.jump_page = Some(*p);
                            }
                        }
                    }
                } else {
                    for (display_idx, &src_page) in tab.page_order.iter().enumerate() {
                        let is_curr = display_idx == tab.current_page;
                        let rot = tab.rotation_by_page.get(src_page).copied().unwrap_or(0);
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(168.0, 178.0), Sense::click_and_drag());
                        let painter = ui.painter();

                        painter.rect_filled(rect, CornerRadius::ZERO, if is_curr { c.accent_soft } else { c.elevated });
                        painter.rect_stroke(
                            rect,
                            CornerRadius::ZERO,
                            Stroke::new(if is_curr { 2.0 } else { 1.0 }, if is_curr { c.accent } else { c.border }),
                            egui::StrokeKind::Inside,
                        );

                        let img_rect = egui::Rect::from_min_max(
                            egui::pos2(rect.left() + 10.0, rect.top() + 8.0),
                            egui::pos2(rect.right() - 10.0, rect.bottom() - 24.0),
                        );
                        painter.rect_filled(img_rect, CornerRadius::ZERO, Color32::WHITE);

                        // Render strictly visible thumbnails
                        if ui.is_rect_visible(rect) {
                            if let Some(tex) = renderer.render_page_texture(
                                ctx,
                                tab.id,
                                &tab.bytes,
                                tab.password.as_deref(),
                                src_page,
                                180,
                                rot,
                            ) {
                                let ts = tex.size_vec2();
                                let sc = (img_rect.width() / ts.x.max(1.0)).min(img_rect.height() / ts.y.max(1.0));
                                let draw = egui::Rect::from_center_size(img_rect.center(), ts * sc);
                                painter.image(
                                    tex.id(),
                                    draw,
                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            }
                        }

                        painter.text(
                            egui::pos2(rect.center().x, rect.bottom() - 12.0),
                            egui::Align2::CENTER_CENTER,
                            format!("{}", display_idx + 1),
                            egui::FontId::proportional(11.0),
                            if is_curr { c.accent } else { c.text_muted },
                        );

                        if resp.clicked() {
                            out.jump_page = Some(display_idx);
                        }
                        if resp.drag_started() {
                            *drag_source = Some(display_idx);
                        }
                        if let Some(from) = *drag_source {
                            if resp.hovered() && from != display_idx {
                                painter.line_segment(
                                    [rect.left_top(), rect.right_top()],
                                    Stroke::new(3.0, c.accent),
                                );
                                if ui.input(|i| i.pointer.any_released()) {
                                    out.reorder = Some((from, display_idx));
                                    *drag_source = None;
                                }
                            }
                        }
                        ui.add_space(6.0);
                    }
                }
            });
        });

    out
}
