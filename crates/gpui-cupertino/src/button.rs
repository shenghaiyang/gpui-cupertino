use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::icon;
use crate::toggle_metrics::ControlSize;
use crate::util::{SurfaceState, overlay, shade, surface_fill, tint, transparent, with_alpha};
use crate::{AccentColor, CupertinoText, CupertinoTheme, TextStyle, theme};

pub fn control_label() -> TextStyle {
    TextStyle::new(13.0, 16.0, 510.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    Borderless,
    Bordered,
    Tinted,
    Prominent,
    Destructive,
    ProminentDestructive,
}

#[derive(Clone, Copy)]
struct Metrics {
    height: f32,
    padding: f32,
    radius: f32,
    label: TextStyle,
}

impl Metrics {
    fn new(size: ControlSize) -> Self {
        let (height, padding, radius, label) = match size {
            ControlSize::Mini => (16.0, 7.0, 4.0, TextStyle::new(10.0, 13.0, 510.0)),
            ControlSize::Small => (20.0, 10.0, 5.0, TextStyle::new(11.0, 13.0, 510.0)),
            ControlSize::Medium => (24.0, 16.0, 6.0, control_label()),
            ControlSize::Large => (28.0, 16.0, 14.0, control_label()),
            ControlSize::ExtraLarge => (36.0, 16.0, 18.0, control_label()),
        };
        Self {
            height,
            padding,
            radius,
            label,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    idle: Rgba,
    pressed: Rgba,
    disabled: Rgba,
    label: Rgba,
    pressed_label: Rgba,
    disabled_label: Rgba,
}

fn accent(theme: &CupertinoTheme) -> Rgba {
    if theme.appearance.is_vibrant() {
        theme
            .colors
            .vibrant_accent(theme.colors.accent)
            .unwrap_or_else(|| theme.colors.system_accent())
    } else {
        theme.colors.system_accent()
    }
}

fn neutral_label(theme: &CupertinoTheme) -> Rgba {
    if theme.appearance.is_dark() {
        if theme.appearance.is_vibrant() {
            rgba(0xFFFFFFF5)
        } else {
            rgb(0xFFFFFF)
        }
    } else {
        rgb(0x363636)
    }
}

fn neutral_palette(theme: &CupertinoTheme, label: Rgba) -> Palette {
    let dark = theme.appearance.is_dark();
    let glass = theme.appearance.is_vibrant();
    let disabled_label = if glass {
        if dark { rgb(0x4C4C4C) } else { rgb(0xB2B2B2) }
    } else if dark {
        rgba(0xFFFFFF40)
    } else {
        rgba(0x00000040)
    };
    Palette {
        idle: surface_fill(theme, SurfaceState::Idle),
        pressed: surface_fill(theme, SurfaceState::Pressed),
        disabled: surface_fill(theme, SurfaceState::Disabled),
        label,
        pressed_label: label,
        disabled_label,
    }
}

fn button_palette(theme: &CupertinoTheme, style: ButtonStyle, inactive: bool) -> Palette {
    let dark = theme.appearance.is_dark();
    let glass = theme.appearance.is_vibrant();
    let accent = accent(theme);
    let destructive = theme.colors.accent_color(AccentColor::Red);
    let white = rgb(0xFFFFFF);

    if inactive {
        return match style {
            ButtonStyle::Borderless => borderless_palette(theme, true),
            ButtonStyle::Destructive => {
                let label = if !dark && !glass {
                    rgba(0x000000D9)
                } else {
                    neutral_label(theme)
                };
                neutral_palette(theme, label)
            }
            _ => neutral_palette(theme, neutral_label(theme)),
        };
    }

    match style {
        ButtonStyle::Borderless => borderless_palette(theme, false),
        ButtonStyle::Bordered => neutral_palette(theme, neutral_label(theme)),
        ButtonStyle::Tinted => {
            let accent = theme.colors.system_accent();
            let (base, idle, pressed, disabled) = if glass {
                if dark {
                    (tint(accent, 0.03), 0.20, 0.30, 0.10)
                } else {
                    (shade(accent, 0.02), 0.20, 0.30, 0.10)
                }
            } else if dark {
                (tint(accent, 0.14), 0.20, 0.28, 0.12)
            } else {
                (shade(accent, 0.10), 0.22, 0.28, 0.10)
            };
            Palette {
                idle: with_alpha(base, idle),
                pressed: with_alpha(base, pressed),
                disabled: with_alpha(base, disabled),
                label: accent,
                pressed_label: accent,
                disabled_label: with_alpha(accent, if glass { 0.25 } else { 0.4 }),
            }
        }
        ButtonStyle::Prominent => {
            let vibrant = theme
                .colors
                .vibrant_accent(theme.colors.accent)
                .unwrap_or(accent);
            let (idle, pressed) = if glass {
                (
                    vibrant,
                    if dark {
                        tint(vibrant, 0.14)
                    } else {
                        shade(vibrant, 0.15)
                    },
                )
            } else if dark {
                (accent, tint(vibrant, 0.10))
            } else {
                (shade(accent, 0.03), shade(vibrant, 0.10))
            };
            Palette {
                idle,
                pressed,
                disabled: with_alpha(vibrant, 0.4),
                label: white,
                pressed_label: white,
                disabled_label: with_alpha(white, 0.5),
            }
        }
        ButtonStyle::Destructive => {
            let (base, idle, pressed, disabled) = if glass {
                if dark {
                    (tint(destructive, 0.03), 0.20, 0.30, 0.10)
                } else {
                    (shade(destructive, 0.02), 0.20, 0.30, 0.10)
                }
            } else if dark {
                (tint(destructive, 0.14), 0.20, 0.28, 0.12)
            } else {
                (shade(destructive, 0.10), 0.20, 0.28, 0.10)
            };
            Palette {
                idle: with_alpha(base, idle),
                pressed: with_alpha(base, pressed),
                disabled: with_alpha(base, disabled),
                label: destructive,
                pressed_label: destructive,
                disabled_label: with_alpha(destructive, if glass { 0.25 } else { 0.4 }),
            }
        }
        ButtonStyle::ProminentDestructive => {
            let vibrant = theme
                .colors
                .vibrant_accent(AccentColor::Red)
                .unwrap_or(destructive);
            let idle = if glass { rgb(0xFF4747) } else { destructive };
            let pressed = if glass {
                if dark {
                    tint(idle, 0.15)
                } else {
                    shade(vibrant, 0.15)
                }
            } else if dark {
                tint(vibrant, 0.10)
            } else {
                shade(vibrant, 0.10)
            };
            Palette {
                idle,
                pressed,
                disabled: with_alpha(
                    if glass { vibrant } else { destructive },
                    if glass { 0.5 } else { 0.4 },
                ),
                label: white,
                pressed_label: white,
                disabled_label: with_alpha(white, 0.5),
            }
        }
    }
}

fn borderless_palette(theme: &CupertinoTheme, inactive: bool) -> Palette {
    let accent = accent(theme);
    let label = if inactive && theme.appearance.is_vibrant() {
        shade(accent, 0.18)
    } else {
        accent
    };
    Palette {
        idle: transparent(),
        pressed: transparent(),
        disabled: transparent(),
        label,
        pressed_label: shade(accent, 0.18),
        disabled_label: with_alpha(accent, 0.5),
    }
}

fn toggle_palette(theme: &CupertinoTheme, on: bool, inactive: bool) -> Palette {
    let dark = theme.appearance.is_dark();
    let glass = theme.appearance.is_vibrant();
    let accent = accent(theme);

    if inactive {
        if glass {
            let (idle, pressed, disabled) = match (dark, on) {
                (false, false) => (rgba(0x0000000F), rgba(0x00000021), rgba(0x00000008)),
                (false, true) => (rgba(0x0000001C), rgba(0x00000033), rgba(0x0000000D)),
                (true, false) => (rgba(0xFFFFFF0F), rgba(0xFFFFFF21), rgba(0xFFFFFF0A)),
                (true, true) => (rgba(0xFFFFFF1C), rgba(0xFFFFFF33), rgba(0xFFFFFF0D)),
            };
            let label = if dark { rgb(0x8A8A8A) } else { rgb(0x737373) };
            let disabled_label = if dark { rgb(0x4C4C4C) } else { rgb(0xB2B2B2) };
            return Palette {
                idle,
                pressed,
                disabled,
                label,
                pressed_label: label,
                disabled_label,
            };
        }
        return neutral_palette(
            theme,
            if dark {
                rgb(0xFFFFFF)
            } else {
                rgba(0x000000D9)
            },
        );
    }

    if glass {
        let (idle, pressed, disabled) = if dark {
            if on {
                (
                    with_alpha(shade(accent, 0.5), 0.40),
                    with_alpha(accent, 0.25),
                    with_alpha(shade(accent, 0.58), 0.48),
                )
            } else {
                (
                    with_alpha(shade(accent, 0.66), 0.27),
                    with_alpha(accent, 0.16),
                    with_alpha(shade(accent, 0.62), 0.08),
                )
            }
        } else if on {
            (
                with_alpha(accent, 0.16),
                with_alpha(accent, 0.30),
                with_alpha(accent, 0.03),
            )
        } else {
            (
                with_alpha(accent, 0.06),
                with_alpha(accent, 0.15),
                with_alpha(accent, 0.03),
            )
        };
        return Palette {
            idle,
            pressed,
            disabled,
            label: accent,
            pressed_label: accent,
            disabled_label: with_alpha(accent, 0.3),
        };
    }

    if on {
        Palette {
            idle: with_alpha(accent, 0.06),
            pressed: with_alpha(accent, 0.16),
            disabled: with_alpha(accent, 0.02),
            label: accent,
            pressed_label: accent,
            disabled_label: with_alpha(accent, 0.4),
        }
    } else {
        Palette {
            idle: overlay(theme, 0.05),
            pressed: overlay(theme, 0.13),
            disabled: overlay(theme, 0.02),
            label: overlay(theme, 0.85),
            pressed_label: overlay(theme, 0.85),
            disabled_label: overlay(theme, 0.25),
        }
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: Option<SharedString>,
    label: SharedString,
    style: ButtonStyle,
    size: ControlSize,
    disabled: bool,
    icon: Option<&'static [u8]>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            label: label.into(),
            style: ButtonStyle::Bordered,
            size: ControlSize::Medium,
            disabled: false,
            icon: None,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, data: &'static [u8]) -> Self {
        self.icon = Some(data);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let palette = button_palette(&theme, self.style, !window.is_window_active());
        render_button(
            self.id,
            self.label,
            self.icon,
            self.size,
            self.disabled,
            self.on_click,
            palette,
        )
    }
}

#[derive(IntoElement)]
pub struct ToggleButton {
    id: Option<SharedString>,
    label: SharedString,
    on: bool,
    size: ControlSize,
    disabled: bool,
    icon: Option<&'static [u8]>,
    on_click: Option<ClickHandler>,
}

impl ToggleButton {
    pub fn new(label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: None,
            label: label.into(),
            on,
            size: ControlSize::Medium,
            disabled: false,
            icon: None,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, data: &'static [u8]) -> Self {
        self.icon = Some(data);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let palette = toggle_palette(&theme, self.on, !window.is_window_active());
        render_button(
            self.id,
            self.label,
            self.icon,
            self.size,
            self.disabled,
            self.on_click,
            palette,
        )
    }
}

fn render_button(
    id: Option<SharedString>,
    label: SharedString,
    icon_data: Option<&'static [u8]>,
    size: ControlSize,
    disabled: bool,
    on_click: Option<ClickHandler>,
    palette: Palette,
) -> impl IntoElement {
    let metrics = Metrics::new(size);
    let element_id = ElementId::Name(id.unwrap_or_else(|| label.clone()));
    let mut element = div()
        .id(element_id)
        .flex_none()
        .h(px(metrics.height))
        .px(px(metrics.padding))
        .rounded(px(metrics.radius))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .whitespace_nowrap()
        .text_style(metrics.label)
        .bg(palette.idle)
        .text_color(palette.label);

    if disabled {
        element = element
            .bg(palette.disabled)
            .text_color(palette.disabled_label)
            .cursor_default();
    } else {
        element = element
            .cursor_pointer()
            .active(move |this| this.bg(palette.pressed).text_color(palette.pressed_label));
        if let Some(handler) = on_click {
            element = element.on_click(move |event, window, cx| handler(event, window, cx));
        }
    }

    if let Some(data) = icon_data {
        let icon_color = if disabled {
            palette.disabled_label
        } else {
            palette.label
        };
        element = element.child(icon(data, icon_color, metrics.label.line_height));
    }

    element.child(label)
}
