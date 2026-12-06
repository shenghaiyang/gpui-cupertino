use gpui::{Pixels, Rgba, px, rgb, rgba};

use crate::Appearance;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Materials {
    pub ultra_thick: Rgba,
    pub thick: Rgba,
    pub medium: Rgba,
    pub thin: Rgba,
    pub ultra_thin: Rgba,
    pub blur_radius: Pixels,
}

impl Materials {
    pub fn new(appearance: Appearance) -> Self {
        let blur_radius = px(60.0);
        if appearance.is_dark() {
            Self {
                ultra_thick: rgba(0x00000080),
                thick: rgba(0x00000066),
                medium: rgba(0x0000004A),
                thin: rgba(0x00000033),
                ultra_thin: rgba(0x0000001A),
                blur_radius,
            }
        } else {
            Self {
                ultra_thick: rgba(0xECECECE0),
                thick: rgba(0xF6F6F6B8),
                medium: rgba(0xF6F6F699),
                thin: rgba(0xF6F6F67A),
                ultra_thin: rgba(0xF6F6F65C),
                blur_radius,
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassShadow {
    pub color: Rgba,
    pub offset_y: Pixels,
    pub blur: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidGlass {
    pub fill: Rgba,
    pub tint: Option<Rgba>,
    pub radius: Pixels,
    pub shadow: Option<GlassShadow>,
    pub highlight: Rgba,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidGlassSet {
    pub large: LiquidGlass,
    pub medium: LiquidGlass,
    pub small: LiquidGlass,
}

impl LiquidGlassSet {
    pub fn new(appearance: Appearance) -> Self {
        let (fill, tint, shadow_color, highlight) = if appearance.is_dark() {
            (
                rgba(0x1A1A1AB3),
                Some(rgba(0x1A1A1AE6)),
                rgba(0x00000073),
                rgb(0xA6A6A6),
            )
        } else {
            (
                rgba(0xFFFFFFB3),
                Some(rgba(0xBFBFBF1A)),
                rgba(0x00000040),
                rgb(0xDBDBDB),
            )
        };

        let large = LiquidGlass {
            fill,
            tint,
            radius: px(34.0),
            shadow: Some(GlassShadow {
                color: shadow_color,
                offset_y: px(18.0),
                blur: px(48.0),
            }),
            highlight,
        };

        let small = if appearance.is_dark() {
            LiquidGlass {
                fill: rgb(0x0D0D0D),
                tint: None,
                radius: px(100.0),
                shadow: None,
                highlight: rgb(0xE6E6E6),
            }
        } else {
            LiquidGlass {
                fill: rgb(0xFBFBFB),
                tint: None,
                radius: px(100.0),
                shadow: None,
                highlight: rgb(0xEBEBEB),
            }
        };

        Self {
            large,
            medium: large,
            small,
        }
    }
}
