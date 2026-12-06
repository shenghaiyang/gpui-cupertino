use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::toggle_metrics::ControlSize;
use crate::util::overlay;
use crate::{CupertinoTheme, theme};
use crate::{Glyph, glyph};

type StepHandler = Rc<dyn Fn(i32, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
struct Metrics {
    width: f32,
    height: f32,
    radius: f32,
    glyph: f32,
    separator_width: f32,
}

impl Metrics {
    fn new(size: ControlSize) -> Self {
        let (width, height, radius, glyph, separator_width) = match size {
            ControlSize::Mini => (13.0, 16.0, 4.0, 11.0, 9.0),
            ControlSize::Small => (17.0, 20.0, 5.0, 14.0, 11.0),
            ControlSize::Medium => (20.0, 24.0, 6.0, 16.0, 14.0),
            ControlSize::Large => (23.0, 28.0, 7.0, 16.0, 15.0),
            ControlSize::ExtraLarge => (30.0, 36.0, 9.0, 16.0, 20.0),
        };
        Self {
            width,
            height,
            radius,
            glyph,
            separator_width,
        }
    }

    fn half_height(self) -> f32 {
        self.height / 2.0
    }
}

struct Palette {
    idle: Rgba,
    pressed: Rgba,
    disabled: Rgba,
    glyph: Rgba,
    disabled_glyph: Rgba,
    separator: Rgba,
}

fn palette(theme: &CupertinoTheme) -> Palette {
    let dark = theme.appearance.is_dark();
    let glass = theme.appearance.is_vibrant();

    let (idle, pressed, disabled) = if glass {
        (
            if dark {
                rgba(0xFFFFFF2B)
            } else {
                rgba(0x0000002E)
            },
            overlay(theme, 0.234),
            overlay(theme, 0.084),
        )
    } else if dark {
        (
            overlay(theme, 0.07),
            overlay(theme, 0.16),
            overlay(theme, 0.04),
        )
    } else {
        (
            overlay(theme, 0.08),
            overlay(theme, 0.16),
            overlay(theme, 0.04),
        )
    };

    let (glyph, disabled_glyph) = if glass {
        if dark {
            (rgba(0xFFFFFFF5), rgb(0x4C4C4C))
        } else {
            (rgb(0x363636), rgb(0xB2B2B2))
        }
    } else {
        (overlay(theme, 1.0), overlay(theme, 0.25))
    };

    Palette {
        idle,
        pressed,
        disabled,
        glyph,
        disabled_glyph,
        separator: overlay(theme, if dark { 0.20 } else { 0.25 }),
    }
}

#[derive(IntoElement)]
pub struct Stepper {
    id: Option<SharedString>,
    disabled: bool,
    size: ControlSize,
    on_step: Option<StepHandler>,
}

impl Stepper {
    pub fn new() -> Self {
        Self {
            id: None,
            disabled: false,
            size: ControlSize::Medium,
            on_step: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_step(mut self, handler: impl Fn(i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(handler));
        self
    }
}

impl Default for Stepper {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size);
        let palette = palette(&theme);
        let base_id = self.id.unwrap_or_else(|| SharedString::from("stepper"));
        let container_id = ElementId::Name(base_id.clone());
        let half_height = metrics.half_height();
        let separator_inset = (metrics.width - metrics.separator_width) / 2.0;

        let half = |suffix: &str, glyph_kind: Glyph, step: i32, top: bool| {
            let mut element = div()
                .id(ElementId::Name(SharedString::from(format!(
                    "{base_id}-{suffix}"
                ))))
                .w_full()
                .h(px(half_height))
                .flex()
                .items_center()
                .justify_center()
                .bg(if self.disabled {
                    palette.disabled
                } else {
                    palette.idle
                })
                .child(glyph(
                    glyph_kind,
                    if self.disabled {
                        palette.disabled_glyph
                    } else {
                        palette.glyph
                    },
                    px(metrics.glyph),
                ));

            element = if top {
                element.rounded_t(px(metrics.radius))
            } else {
                element.rounded_b(px(metrics.radius))
            };

            if self.disabled {
                element = element.cursor_default();
            } else {
                let pressed = palette.pressed;
                element = element
                    .cursor_pointer()
                    .active(move |this| this.bg(pressed));
                if let Some(handler) = self.on_step.clone() {
                    element = element.on_click(move |_, window, cx| handler(step, window, cx));
                }
            }

            element
        };

        div()
            .id(container_id)
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .w(px(metrics.width))
            .h(px(metrics.height))
            .child(half("up", Glyph::ChevronUp, 1, true))
            .child(half("down", Glyph::ChevronDown, -1, false))
            .child(
                div()
                    .absolute()
                    .top(px(half_height - 0.5))
                    .left(px(separator_inset))
                    .w(px(metrics.separator_width))
                    .h(px(1.0))
                    .bg(palette.separator),
            )
    }
}
