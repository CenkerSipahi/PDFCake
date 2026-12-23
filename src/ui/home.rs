use crate::i18n::I18n;
use crate::state::AppConfig;
use crate::theme::{ThemeColors, ThemeMode};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;

pub enum HomeAction {
    None,
    OpenDialog,
    OpenPath(PathBuf),
    RestoreSession,
    ClearHistory,
}

pub fn draw_home(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    c: &ThemeColors,
    mode: ThemeMode,
    i18n: &I18n,
    config: &AppConfig,
    thumb_textures: &mut HashMap<String, egui::TextureHandle>,
) -> HomeAction {
    let mut action = HomeAction::None;

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(c.canvas).inner_margin(28.0))
        .show_inside(ui, |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add_space(18.0);

                // Centered stacked logo-mark.svg + wordmark
                ui.add(
                    egui::Image::new(egui::include_image!("../../public/brand/logo-mark.svg"))
                        .fit_to_exact_size(Vec2::splat(72.0)),
                );
                ui.add_space(6.0);
                let wm = if mode == ThemeMode::Dark {
                    egui::include_image!("../../public/brand/wordmark-dark.svg")
                } else {
                    egui::include_image!("../../public/brand/wordmark.svg")
                };
                ui.add(egui::Image::new(wm).fit_to_exact_size(Vec2::new(164.0, 44.0)));

                ui.add_space(8.0);
                ui.label(
                    RichText::new(i18n.tr("welcome_sub"))
                        .size(13.0)
                        .color(c.text_muted),
                );
                ui.add_space(16.0);

                // Primary action row
                ui.horizontal(|ui| {
                    let avail = ui.available_width();
                    ui.add_space((avail - 310.0).max(0.0) * 0.5);
                    if ui
                        .add_sized(
                            [140.0, 34.0],
                            egui::Button::new(
                                RichText::new(format!("📂  {}", i18n.tr("open")))
                                    .color(c.accent_ink)
                                    .strong(),
                            )
                            .fill(c.accent)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(2)),
                        )
                        .clicked()
                    {
                        action = HomeAction::OpenDialog;
                    }
                    if !config.last_session.is_empty() {
                        if ui
                            .add_sized(
                                [160.0, 34.0],
                                egui::Button::new(
                                    RichText::new(i18n.tr("restore_session")).color(c.text),
                                )
                                .fill(c.elevated)
                                .stroke(Stroke::new(1.0, c.border))
                                .corner_radius(CornerRadius::same(2)),
                            )
                            .clicked()
                        {
                            action = HomeAction::RestoreSession;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new(i18n.tr("drop_hint"))
                        .size(11.0)
                        .color(c.text_muted),
                );
                ui.add_space(24.0);

                // Recent PDFs Grid with First-Page Thumbnails + Name + Full File Path
                let card_zone_w = ui.available_width().min(960.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(card_zone_w, ui.available_height() - 40.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(i18n.tr("recent_files").to_uppercase())
                                    .size(11.0)
                                    .strong()
                                    .color(c.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !config.recents.is_empty()
                                    && ui
                                        .small_button(
                                            RichText::new(i18n.tr("clear_history"))
                                                .color(c.text_muted),
                                        )
                                        .clicked()
                                {
                                    action = HomeAction::ClearHistory;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(10.0);

                        if config.recents.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(36.0);
                                ui.label(
                                    RichText::new(i18n.tr("no_recents"))
                                        .size(12.5)
                                        .color(c.text_muted),
                                );
                            });
                        } else {
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                let cols = ((card_zone_w / 195.0).floor() as usize).clamp(2, 5);
                                let card_w = (card_zone_w - (cols as f32 - 1.0) * 14.0) / cols as f32;
                                egui::Grid::new("recent_pdf_grid")
                                    .spacing(Vec2::splat(14.0))
                                    .show(ui, |ui| {
                                        for (idx, rec) in config.recents.iter().enumerate() {
                                            let thumb_tex = rec.thumb_path.as_ref().and_then(|tp| {
                                                if let Some(t) = thumb_textures.get(tp) {
                                                    return Some(t.clone());
                                                }
                                                let bytes = std::fs::read(tp).ok()?;
                                                let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
                                                let size = [img.width() as usize, img.height() as usize];
                                                let cimg = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
                                                let tex = ctx.load_texture(format!("rec_thumb_{tp}"), cimg, egui::TextureOptions::LINEAR);
                                                thumb_textures.insert(tp.clone(), tex.clone());
                                                Some(tex)
                                            });

                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(card_w, 212.0),
                                                Sense::click(),
                                            );
                                            let hovered = resp.hovered();
                                            let border_col = if hovered { c.accent } else { c.border };
                                            let painter = ui.painter();
                                            painter.rect_filled(rect, CornerRadius::ZERO, c.panel);
                                            painter.rect_stroke(
                                                rect,
                                                CornerRadius::ZERO,
                                                Stroke::new(if hovered { 1.5 } else { 1.0 }, border_col),
                                                egui::StrokeKind::Inside,
                                            );

                                            // First-page preview box
                                            let preview_rect = egui::Rect::from_min_max(
                                                egui::pos2(rect.left() + 8.0, rect.top() + 8.0),
                                                egui::pos2(rect.right() - 8.0, rect.top() + 148.0),
                                            );
                                            painter.rect_filled(preview_rect, CornerRadius::ZERO, Color32::WHITE);
                                            if let Some(tex) = thumb_tex {
                                                let tsize = tex.size_vec2();
                                                let scale = (preview_rect.width() / tsize.x.max(1.0))
                                                    .min(preview_rect.height() / tsize.y.max(1.0));
                                                let dw = tsize.x * scale;
                                                let dh = tsize.y * scale;
                                                let draw_rect = egui::Rect::from_center_size(
                                                    preview_rect.center(),
                                                    Vec2::new(dw, dh),
                                                );
                                                painter.image(
                                                    tex.id(),
                                                    draw_rect,
                                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                    Color32::WHITE,
                                                );
                                            } else {
                                                painter.text(
                                                    preview_rect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    "PDF",
                                                    egui::FontId::proportional(18.0),
                                                    c.accent,
                                                );
                                            }

                                            // Name box + file path box
                                            let name_pos = egui::pos2(rect.left() + 8.0, rect.top() + 158.0);
                                            let name_short = if rec.name.chars().count() > 26 {
                                                format!("{}…", rec.name.chars().take(25).collect::<String>())
                                            } else {
                                                rec.name.clone()
                                            };
                                            painter.text(
                                                name_pos,
                                                egui::Align2::LEFT_TOP,
                                                name_short,
                                                egui::FontId::proportional(12.0),
                                                c.text,
                                            );

                                            let path_pos = egui::pos2(rect.left() + 8.0, rect.top() + 178.0);
                                            let path_short = if rec.path.chars().count() > 30 {
                                                let tail: String = rec.path.chars().rev().take(29).collect::<Vec<_>>().into_iter().rev().collect();
                                                format!("…{tail}")
                                            } else {
                                                rec.path.clone()
                                            };
                                            painter.text(
                                                path_pos,
                                                egui::Align2::LEFT_TOP,
                                                path_short,
                                                egui::FontId::proportional(9.5),
                                                c.text_muted,
                                            );

                                            if resp.on_hover_text(&rec.path).clicked() {
                                                action = HomeAction::OpenPath(PathBuf::from(&rec.path));
                                            }

                                            if (idx + 1) % cols == 0 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            });
                        }
                    },
                );

                // Copyright Footer
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.label(
                        RichText::new("© 2026 Cenker Sipahi · PDFCake v0.6.0 (MIT License)")
                            .size(11.0)
                            .color(c.text_muted),
                    );
                });
            });
        });

    action
}
