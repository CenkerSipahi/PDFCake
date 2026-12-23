use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PaletteId {
    #[default]
    CrimsonMint,
    NordicDusk,
    SkyPorcelain,
    BerryLavender,
}

impl PaletteId {
    pub const ALL: [PaletteId; 4] = [
        PaletteId::CrimsonMint,
        PaletteId::NordicDusk,
        PaletteId::SkyPorcelain,
        PaletteId::BerryLavender,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PaletteId::CrimsonMint => "Crimson Mint",
            PaletteId::NordicDusk => "Nordic Dusk",
            PaletteId::SkyPorcelain => "Sky Porcelain",
            PaletteId::BerryLavender => "Berry Lavender",
        }
    }

    pub fn swatches(self) -> [Color32; 3] {
        match self {
            PaletteId::CrimsonMint => [
                hex(0xBA1200),
                hex(0xE9FFF9),
                hex(0x439775),
            ],
            PaletteId::NordicDusk => [
                hex(0x586BA4),
                hex(0x324376),
                hex(0xF5DD90),
            ],
            PaletteId::SkyPorcelain => [
                hex(0x4392F1),
                hex(0xECE8EF),
                hex(0xE3EBFF),
            ],
            PaletteId::BerryLavender => [
                hex(0xA30B37),
                hex(0xBD6B73),
                hex(0xBBB6DF),
            ],
        }
    }
}

pub const fn hex(c: u32) -> Color32 {
    Color32::from_rgb(
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
    )
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    /// Outer chrome / titlebar (`#2c2d32` in Discord Dark)
    pub chrome: Color32,
    /// Main reading viewport background (`#323339` in Discord Dark)
    pub canvas: Color32,
    /// Side panels / ribbon / rails (`#36373e` in Discord Dark)
    pub panel: Color32,
    /// Cards / inputs / hover (`#414248` in Discord Dark)
    pub elevated: Color32,
    /// Crisp 1px borders
    pub border: Color32,
    /// Primary text
    pub text: Color32,
    /// Muted / secondary text
    pub text_muted: Color32,
    /// Primary accent (highlights, walkthrough border, active states)
    pub accent: Color32,
    /// Secondary accent (complementary tone from chosen palette)
    pub accent_secondary: Color32,
    /// Text drawn on solid accent button
    pub accent_ink: Color32,
    /// Soft tint of accent for subtle active backgrounds
    pub accent_soft: Color32,
}

impl ThemeColors {
    pub fn resolve(mode: ThemeMode, palette: PaletteId) -> Self {
        let [p1, p2, p3] = palette.swatches();
        match mode {
            // Discord-inspired dark mode surfaces + selected palette accents
            ThemeMode::Dark => {
                let (accent, accent_secondary, accent_ink, accent_soft) = match palette {
                    PaletteId::CrimsonMint => (p3, hex(0xE04F3E), hex(0x0E1A15), Color32::from_rgba_unmultiplied(67, 151, 117, 52)),
                    PaletteId::NordicDusk => (p3, p1, hex(0x1E2230), Color32::from_rgba_unmultiplied(88, 107, 164, 65)),
                    PaletteId::SkyPorcelain => (p1, p3, Color32::WHITE, Color32::from_rgba_unmultiplied(67, 146, 241, 56)),
                    PaletteId::BerryLavender => (p2, p3, Color32::WHITE, Color32::from_rgba_unmultiplied(163, 11, 55, 68)),
                };
                Self {
                    chrome: hex(0x2C2D32),
                    canvas: hex(0x323339),
                    panel: hex(0x36373E),
                    elevated: hex(0x414248),
                    border: hex(0x4C4E57),
                    text: hex(0xF2F3F5),
                    text_muted: hex(0xB5BAC1),
                    accent,
                    accent_secondary,
                    accent_ink,
                    accent_soft,
                }
            }
            // Light mode derived from selected palette
            ThemeMode::Light => match palette {
                PaletteId::CrimsonMint => Self {
                    chrome: hex(0xE1F4EE),
                    canvas: hex(0xF4FCF9),
                    panel: hex(0xE9FFF9),
                    elevated: Color32::WHITE,
                    border: hex(0xBBDCD2),
                    text: hex(0x1B2622),
                    text_muted: hex(0x496159),
                    accent: p1, // #BA1200
                    accent_secondary: p3, // #439775
                    accent_ink: Color32::WHITE,
                    accent_soft: Color32::from_rgba_unmultiplied(186, 18, 0, 26),
                },
                PaletteId::NordicDusk => Self {
                    chrome: hex(0xE6E9F2),
                    canvas: hex(0xF6F7FB),
                    panel: hex(0xECEFF7),
                    elevated: Color32::WHITE,
                    border: hex(0xC6CEE2),
                    text: hex(0x1D253C),
                    text_muted: hex(0x525D7B),
                    accent: p2, // #324376
                    accent_secondary: p1, // #586BA4
                    accent_ink: Color32::WHITE,
                    accent_soft: Color32::from_rgba_unmultiplied(88, 107, 164, 34),
                },
                PaletteId::SkyPorcelain => Self {
                    chrome: hex(0xDCE4F9),
                    canvas: hex(0xF5F6FA),
                    panel: hex(0xE3EBFF),
                    elevated: Color32::WHITE,
                    border: hex(0xC5CEE8),
                    text: hex(0x1E2638),
                    text_muted: hex(0x546078),
                    accent: p1, // #4392F1
                    accent_secondary: p2,
                    accent_ink: Color32::WHITE,
                    accent_soft: Color32::from_rgba_unmultiplied(67, 146, 241, 32),
                },
                PaletteId::BerryLavender => Self {
                    chrome: hex(0xE8E4F3),
                    canvas: hex(0xF7F5FB),
                    panel: hex(0xEEEAF7),
                    elevated: Color32::WHITE,
                    border: hex(0xCFC9E1),
                    text: hex(0x281B29),
                    text_muted: hex(0x635066),
                    accent: p1, // #A30B37
                    accent_secondary: p2,
                    accent_ink: Color32::WHITE,
                    accent_soft: Color32::from_rgba_unmultiplied(163, 11, 55, 28),
                },
            },
        }
    }
}

pub fn apply_egui_theme(ctx: &egui::Context, mode: ThemeMode, palette: PaletteId) -> ThemeColors {
    let c = ThemeColors::resolve(mode, palette);
    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    visuals.panel_fill = c.panel;
    visuals.window_fill = c.panel;
    visuals.extreme_bg_color = c.canvas;
    visuals.faint_bg_color = c.elevated;
    visuals.override_text_color = Some(c.text);

    // Sharp architectural desktop geometry (2px buttons/inputs, 4px modals)
    let r2 = CornerRadius::same(2);
    let r4 = CornerRadius::same(4);

    visuals.window_corner_radius = r4;
    visuals.menu_corner_radius = r2;
    visuals.window_stroke = Stroke::new(1.0, c.border);

    visuals.widgets.noninteractive.bg_fill = c.panel;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, c.text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.border);
    visuals.widgets.noninteractive.corner_radius = r2;

    visuals.widgets.inactive.bg_fill = c.elevated;
    visuals.widgets.inactive.weak_bg_fill = c.elevated;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, c.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, c.border);
    visuals.widgets.inactive.corner_radius = r2;

    visuals.widgets.hovered.bg_fill = c.elevated;
    visuals.widgets.hovered.weak_bg_fill = c.accent_soft;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, c.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, c.accent);
    visuals.widgets.hovered.corner_radius = r2;

    visuals.widgets.active.bg_fill = c.accent;
    visuals.widgets.active.weak_bg_fill = c.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, c.accent_ink);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, c.accent);
    visuals.widgets.active.corner_radius = r2;

    visuals.selection.bg_fill = c.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, c.accent);

    ctx.set_visuals(visuals);
    c
}
