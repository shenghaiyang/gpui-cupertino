use gpui::{Rgba, rgb, rgba};

use crate::Appearance;

const ACCENT_COUNT: usize = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentColor {
    Red,
    Orange,
    Yellow,
    Green,
    Mint,
    Teal,
    Cyan,
    Blue,
    Indigo,
    Purple,
    Pink,
    Brown,
    Gray,
}

impl AccentColor {
    pub const ALL: [AccentColor; ACCENT_COUNT] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Mint,
        Self::Teal,
        Self::Cyan,
        Self::Blue,
        Self::Indigo,
        Self::Purple,
        Self::Pink,
        Self::Brown,
        Self::Gray,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Orange => "Orange",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::Mint => "Mint",
            Self::Teal => "Teal",
            Self::Cyan => "Cyan",
            Self::Blue => "Blue",
            Self::Indigo => "Indigo",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Brown => "Brown",
            Self::Gray => "Gray",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Debug)]
pub struct Colors {
    pub window_background: Rgba,
    pub label: Rgba,
    pub secondary_label: Rgba,
    pub tertiary_label: Rgba,
    pub quaternary_label: Rgba,
    pub quinary_label: Rgba,
    pub seximal_label: Rgba,
    pub primary_fill: Rgba,
    pub secondary_fill: Rgba,
    pub tertiary_fill: Rgba,
    pub quaternary_fill: Rgba,
    pub quinary_fill: Rgba,
    pub accent: AccentColor,
    opaque_accents: [Rgba; ACCENT_COUNT],
    vibrant_accents: [Option<Rgba>; ACCENT_COUNT],
}

impl Colors {
    pub fn new(appearance: Appearance) -> Self {
        let dark = appearance.is_dark();
        let vibrant = appearance.is_vibrant();

        let (
            label,
            secondary_label,
            tertiary_label,
            quaternary_label,
            quinary_label,
            seximal_label,
        ) = if vibrant {
            if dark {
                (
                    rgb(0xF5F5F5),
                    rgb(0x8A8A8A),
                    rgb(0x404040),
                    rgb(0x262626),
                    rgb(0x111111),
                    rgb(0x111111),
                )
            } else {
                (
                    rgb(0x1A1A1A),
                    rgb(0x727272),
                    rgb(0xBFBFBF),
                    rgb(0xD9D9D9),
                    rgb(0xE6E6E6),
                    rgb(0xE6E6E6),
                )
            }
        } else if dark {
            (
                rgba(0xFFFFFFD9),
                rgba(0xFFFFFF8C),
                rgba(0xFFFFFF40),
                rgba(0xFFFFFF1A),
                rgba(0xFFFFFF0D),
                rgba(0xFFFFFF08),
            )
        } else {
            (
                rgba(0x000000D9),
                rgba(0x00000080),
                rgba(0x00000040),
                rgba(0x0000001A),
                rgba(0x0000000D),
                rgba(0x00000008),
            )
        };

        let (primary_fill, secondary_fill, tertiary_fill, quaternary_fill, quinary_fill) =
            if vibrant {
                if dark {
                    (
                        rgb(0x242424),
                        rgb(0x141414),
                        rgb(0x0D0D0D),
                        rgb(0x090909),
                        rgb(0x070707),
                    )
                } else {
                    (
                        rgb(0xD9D9D9),
                        rgb(0xD9D9D9),
                        rgb(0xF2F2F2),
                        rgb(0xF7F7F7),
                        rgb(0xFBFBFB),
                    )
                }
            } else if dark {
                (
                    rgba(0xFFFFFF1A),
                    rgba(0xFFFFFF14),
                    rgba(0xFFFFFF0D),
                    rgba(0xFFFFFF08),
                    rgba(0xFFFFFF05),
                )
            } else {
                (
                    rgba(0x0000001A),
                    rgba(0x00000014),
                    rgba(0x0000000D),
                    rgba(0x00000008),
                    rgba(0x00000005),
                )
            };

        let opaque_accents = if dark {
            [
                rgb(0xFF4245),
                rgb(0xFF9230),
                rgb(0xFFD600),
                rgb(0x30D158),
                rgb(0x00DAC3),
                rgb(0x00D2E0),
                rgb(0x3CD3FE),
                rgb(0x0091FF),
                rgb(0x6D7CFF),
                rgb(0xDB34F2),
                rgb(0xFF375F),
                rgb(0xB78A66),
                rgb(0x98989F),
            ]
        } else {
            [
                rgb(0xFF383C),
                rgb(0xFF8D28),
                rgb(0xFFCC00),
                rgb(0x34C759),
                rgb(0x00C8B3),
                rgb(0x00C3D0),
                rgb(0x00C0E8),
                rgb(0x0088FF),
                rgb(0x6155F5),
                rgb(0xCB30E0),
                rgb(0xFF2D55),
                rgb(0xAC7F5E),
                rgb(0x8E8E93),
            ]
        };

        let vibrant_accents = if dark {
            [
                Some(rgb(0xFF4747)),
                Some(rgb(0xFF9E33)),
                Some(rgb(0xFFE014)),
                Some(rgb(0x3BDB63)),
                Some(rgb(0x2DE0CD)),
                Some(rgb(0x2DD7E0)),
                Some(rgb(0x47D8FC)),
                Some(rgb(0x0A99FF)),
                Some(rgb(0x7163FF)),
                Some(rgb(0xE647FC)),
                Some(rgb(0xFF4169)),
                None,
                Some(rgb(0xC29672)),
            ]
        } else {
            [
                Some(rgb(0xF52F32)),
                Some(rgb(0xF58625)),
                Some(rgb(0xF5C200)),
                Some(rgb(0x26BF4D)),
                Some(rgb(0x00BDA9)),
                Some(rgb(0x00B3BF)),
                Some(rgb(0x00ABCF)),
                Some(rgb(0x0078F0)),
                Some(rgb(0x5C50E6)),
                Some(rgb(0xB72BC9)),
                Some(rgb(0xF5234B)),
                None,
                Some(rgb(0x9E7354)),
            ]
        };

        Self {
            window_background: if dark { rgb(0x1E1E1E) } else { rgb(0xFFFFFF) },
            label,
            secondary_label,
            tertiary_label,
            quaternary_label,
            quinary_label,
            seximal_label,
            primary_fill,
            secondary_fill,
            tertiary_fill,
            quaternary_fill,
            quinary_fill,
            accent: AccentColor::Blue,
            opaque_accents,
            vibrant_accents,
        }
    }

    pub fn accent_color(&self, color: AccentColor) -> Rgba {
        self.opaque_accents[color.index()]
    }

    pub fn vibrant_accent(&self, color: AccentColor) -> Option<Rgba> {
        self.vibrant_accents[color.index()]
    }

    pub fn system_accent(&self) -> Rgba {
        self.accent_color(self.accent)
    }
}
