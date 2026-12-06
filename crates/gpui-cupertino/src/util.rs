use gpui::{Rgba, rgb, rgba};

use crate::CupertinoTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceState {
    Idle,
    Pressed,
    Disabled,
}

pub(crate) fn surface_fill(theme: &CupertinoTheme, state: SurfaceState) -> Rgba {
    let dark = theme.appearance.is_dark();
    if theme.appearance.is_vibrant() {
        match (dark, state) {
            (false, SurfaceState::Idle) => rgba(0x0000002E),
            (false, SurfaceState::Pressed) => rgba(0x0000003C),
            (false, SurfaceState::Disabled) => rgba(0x00000015),
            (true, SurfaceState::Idle) => rgba(0xFFFFFF2A),
            (true, SurfaceState::Pressed) => rgba(0xFFFFFF3C),
            (true, SurfaceState::Disabled) => rgba(0xFFFFFF15),
        }
    } else {
        match state {
            SurfaceState::Idle => overlay(theme, if dark { 0.07 } else { 0.08 }),
            SurfaceState::Pressed => overlay(theme, 0.16),
            SurfaceState::Disabled => overlay(theme, 0.04),
        }
    }
}

pub(crate) fn with_alpha(color: Rgba, alpha: f32) -> Rgba {
    Rgba { a: alpha, ..color }
}

pub(crate) fn shade(color: Rgba, amount: f32) -> Rgba {
    Rgba {
        r: color.r * (1.0 - amount),
        g: color.g * (1.0 - amount),
        b: color.b * (1.0 - amount),
        a: color.a,
    }
}

pub(crate) fn tint(color: Rgba, amount: f32) -> Rgba {
    Rgba {
        r: color.r + (1.0 - color.r) * amount,
        g: color.g + (1.0 - color.g) * amount,
        b: color.b + (1.0 - color.b) * amount,
        a: color.a,
    }
}

pub(crate) fn overlay(theme: &CupertinoTheme, alpha: f32) -> Rgba {
    let base = if theme.appearance.is_dark() {
        rgb(0xFFFFFF)
    } else {
        rgb(0x000000)
    };
    with_alpha(base, alpha)
}

pub(crate) fn transparent() -> Rgba {
    with_alpha(rgb(0xFFFFFF), 0.0)
}
