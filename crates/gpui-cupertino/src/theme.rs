use gpui::{App, Global, Window, WindowAppearance};

use crate::color::{AccentColor, Colors};
use crate::material::{LiquidGlassSet, Materials};
use crate::typography::Typography;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
    VibrantLight,
    VibrantDark,
}

impl Appearance {
    pub const ALL: [Appearance; 4] = [
        Self::Light,
        Self::Dark,
        Self::VibrantLight,
        Self::VibrantDark,
    ];

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::VibrantDark)
    }

    pub fn is_vibrant(self) -> bool {
        matches!(self, Self::VibrantLight | Self::VibrantDark)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::VibrantLight => "Vibrant Light",
            Self::VibrantDark => "Vibrant Dark",
        }
    }
}

impl From<WindowAppearance> for Appearance {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light => Self::Light,
            WindowAppearance::Dark => Self::Dark,
            WindowAppearance::VibrantLight => Self::VibrantLight,
            WindowAppearance::VibrantDark => Self::VibrantDark,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CupertinoTheme {
    pub appearance: Appearance,
    pub colors: Colors,
    pub materials: Materials,
    pub glass: LiquidGlassSet,
    pub typography: Typography,
}

impl CupertinoTheme {
    pub fn new(appearance: Appearance) -> Self {
        Self {
            appearance,
            colors: Colors::new(appearance),
            materials: Materials::new(appearance),
            glass: LiquidGlassSet::new(appearance),
            typography: Typography::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ThemeConfig {
    pub appearance: Option<Appearance>,
    pub accent: AccentColor,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            appearance: None,
            accent: AccentColor::Blue,
        }
    }
}

impl Global for ThemeConfig {}

pub fn init(cx: &mut App) {
    cx.set_global(ThemeConfig::default());
}

pub fn theme(window: &Window, cx: &App) -> CupertinoTheme {
    let config = cx.try_global::<ThemeConfig>();
    let appearance = config
        .and_then(|config| config.appearance)
        .unwrap_or_else(|| window.appearance().into());
    let mut theme = CupertinoTheme::new(appearance);
    if let Some(config) = config {
        theme.colors.accent = config.accent;
    }
    theme
}
