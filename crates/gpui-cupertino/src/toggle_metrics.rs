use gpui::Rgba;

use crate::CupertinoTheme;
use crate::util::overlay;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlSize {
    Mini,
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl ControlSize {
    pub const ALL: [ControlSize; 5] = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Medium,
        ControlSize::Large,
        ControlSize::ExtraLarge,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mini => "Mn",
            Self::Small => "Sm",
            Self::Medium => "Rg",
            Self::Large => "Lg",
            Self::ExtraLarge => "XL",
        }
    }

    pub fn checkbox_size(self) -> f32 {
        match self {
            Self::Mini => 12.0,
            Self::Small => 14.0,
            Self::Medium => 16.0,
            Self::Large | Self::ExtraLarge => 18.0,
        }
    }

    pub fn checkbox_gap(self) -> f32 {
        match self {
            Self::Mini => 3.0,
            Self::Small => 4.0,
            Self::Medium | Self::Large => 5.0,
            Self::ExtraLarge => 7.0,
        }
    }

    pub fn radio_gap(self) -> f32 {
        match self {
            Self::Mini | Self::Small | Self::Medium => 3.0,
            Self::Large => 5.0,
            Self::ExtraLarge => 7.0,
        }
    }

    pub fn switch_metrics(self) -> (f32, f32, f32, f32) {
        match self {
            Self::Mini => (36.0, 16.0, 21.0, 1.5),
            Self::Small => (44.0, 20.0, 26.0, 2.0),
            Self::Medium => (54.0, 24.0, 32.0, 2.0),
            Self::Large => (64.0, 28.0, 38.0, 2.0),
            Self::ExtraLarge => (80.0, 36.0, 47.0, 3.0),
        }
    }
}

pub fn control_colors(
    theme: &CupertinoTheme,
    selected: bool,
    pressed: bool,
    inactive: bool,
    disabled: bool,
) -> (Rgba, Rgba) {
    let dark = theme.appearance.is_dark();
    let accent = theme.colors.system_accent();
    let base = overlay(theme, 0.10);

    let background = if selected {
        if inactive {
            if disabled {
                overlay(theme, 0.03)
            } else {
                overlay(theme, 0.14)
            }
        } else if disabled {
            accent
        } else if pressed {
            overlay_color(overlay(theme, if dark { 0.08 } else { 0.07 }), accent)
        } else {
            accent
        }
    } else if disabled {
        overlay(theme, if inactive { 0.03 } else { 0.05 })
    } else if pressed {
        overlay(theme, 0.19)
    } else {
        base
    };

    let glyph_color = if dark {
        gpui::rgb(0x1E1E1E)
    } else {
        gpui::rgb(0xFFFFFF)
    };
    let glyph_color = if disabled && !inactive {
        Rgba {
            a: 0.5,
            ..glyph_color
        }
    } else {
        glyph_color
    };

    (background, glyph_color)
}

fn overlay_color(top: Rgba, bottom: Rgba) -> Rgba {
    let a = top.a;
    Rgba {
        r: top.r * a + bottom.r * (1.0 - a),
        g: top.g * a + bottom.g * (1.0 - a),
        b: top.b * a + bottom.b * (1.0 - a),
        a: 1.0,
    }
}
