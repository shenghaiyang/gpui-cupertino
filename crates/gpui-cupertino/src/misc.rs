use std::rc::Rc;

use gpui::{
    App, BoxShadow, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgba,
};

use crate::toggle_metrics::ControlSize;
use crate::util::{SurfaceState, overlay, shade, surface_fill, tint};
use crate::{CupertinoText, theme};
use crate::{Glyph, glyph};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
struct ColorWellMetrics {
    width: f32,
    height: f32,
    radius: f32,
    swatch_radius: f32,
}

impl ColorWellMetrics {
    fn new(size: ControlSize) -> Self {
        match size {
            ControlSize::Mini => Self {
                width: 32.0,
                height: 16.0,
                radius: 8.0,
                swatch_radius: 5.0,
            },
            ControlSize::Small => Self {
                width: 40.0,
                height: 20.0,
                radius: 10.0,
                swatch_radius: 7.0,
            },
            ControlSize::Medium => Self {
                width: 48.0,
                height: 24.0,
                radius: 12.0,
                swatch_radius: 9.0,
            },
            ControlSize::Large => Self {
                width: 56.0,
                height: 28.0,
                radius: 14.0,
                swatch_radius: 11.0,
            },
            ControlSize::ExtraLarge => Self {
                width: 72.0,
                height: 36.0,
                radius: 18.0,
                swatch_radius: 15.0,
            },
        }
    }
}

#[derive(IntoElement)]
pub struct ColorWell {
    id: Option<SharedString>,
    color: Rgba,
    selected: bool,
    disabled: bool,
    size: ControlSize,
    on_click: Option<ClickHandler>,
}

impl ColorWell {
    pub fn new(color: Rgba) -> Self {
        Self {
            id: None,
            color,
            selected: false,
            disabled: false,
            size: ControlSize::Medium,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorWell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = ColorWellMetrics::new(self.size);
        let accent = theme.colors.system_accent();
        let background = if self.disabled {
            surface_fill(&theme, SurfaceState::Disabled)
        } else if self.selected {
            if theme.appearance.is_dark() {
                tint(accent, 0.06)
            } else {
                shade(accent, 0.06)
            }
        } else {
            surface_fill(&theme, SurfaceState::Idle)
        };

        let mut swatch = div()
            .w_full()
            .h_full()
            .rounded(px(metrics.swatch_radius))
            .bg(self.color)
            .border_1()
            .border_color(rgba(0x0000001A));
        if self.disabled {
            swatch = swatch.opacity(0.5);
        }

        let mut element = div()
            .id(ElementId::Name(
                self.id.unwrap_or_else(|| SharedString::from("color-well")),
            ))
            .w(px(metrics.width))
            .h(px(metrics.height))
            .p(px(3.0))
            .rounded(px(metrics.radius))
            .bg(background)
            .child(swatch);

        if self.disabled {
            element = element.cursor_default();
        } else {
            element = element.cursor_pointer();
            if let Some(handler) = self.on_click {
                element = element.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }

        element
    }
}

#[derive(IntoElement)]
pub struct ImageWell {
    child: Option<gpui::AnyElement>,
    disabled: bool,
}

impl ImageWell {
    pub fn new() -> Self {
        Self {
            child: None,
            disabled: false,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Default for ImageWell {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ImageWell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let mut element = div()
            .w(px(28.0))
            .h(px(28.0))
            .rounded(px(2.0))
            .bg(overlay(&theme, 0.02))
            .shadow(vec![
                BoxShadow::new(px(0.0), px(0.0), rgba(0x0000000D).into()).spread_radius(px(1.5)),
                BoxShadow::new(px(0.0), px(0.0), rgba(0xFFFFFF).into()).spread_radius(px(1.0)),
                BoxShadow::new(px(0.0), px(0.0), rgba(0x0000000D).into())
                    .spread_radius(px(0.5))
                    .inset(),
            ])
            .flex()
            .items_center()
            .justify_center()
            .child(div().w(px(24.0)).h(px(24.0)).children(self.child));

        if self.disabled {
            element = element.opacity(0.5);
        }

        element
    }
}

#[derive(IntoElement)]
pub struct DisclosureButton {
    id: Option<SharedString>,
    disclosed: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl DisclosureButton {
    pub fn new(disclosed: bool) -> Self {
        Self {
            id: None,
            disclosed,
            disabled: false,
            on_click: None,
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DisclosureButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let hover = overlay(&theme, 0.08);
        let pressed = overlay(&theme, 0.16);
        let glyph_kind = if self.disclosed {
            Glyph::ChevronDown
        } else {
            Glyph::ChevronRight
        };
        let color = if self.disabled {
            theme.colors.tertiary_label
        } else {
            theme.colors.label
        };

        let mut element = div()
            .id(ElementId::Name(
                self.id
                    .unwrap_or_else(|| SharedString::from("disclosure-button")),
            ))
            .w(px(24.0))
            .h(px(24.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .child(glyph(glyph_kind, color, px(12.0)));

        if self.disabled {
            element = element.cursor_default();
        } else {
            element = element
                .cursor_pointer()
                .hover(move |this| this.bg(hover))
                .active(move |this| this.bg(pressed));
            if let Some(handler) = self.on_click {
                element = element.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }

        element
    }
}

#[derive(IntoElement)]
pub struct GroupBox {
    title: SharedString,
    child: gpui::AnyElement,
}

impl GroupBox {
    pub fn new(title: impl Into<SharedString>, child: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for GroupBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .text_style(theme.typography.footnote.emphasized)
                    .text_color(theme.colors.secondary_label)
                    .child(self.title),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(overlay(&theme, 0.1))
                    .child(self.child),
            )
    }
}

#[derive(IntoElement)]
pub struct ArrowButton {
    id: Option<SharedString>,
    direction: Glyph,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl ArrowButton {
    pub fn new(direction: Glyph) -> Self {
        Self {
            id: None,
            direction,
            disabled: false,
            on_click: None,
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ArrowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let hover = overlay(&theme, 0.08);
        let pressed = overlay(&theme, 0.16);
        let color = if self.disabled {
            theme.colors.tertiary_label
        } else {
            theme.colors.label
        };

        let mut element = div()
            .id(ElementId::Name(
                self.id
                    .unwrap_or_else(|| SharedString::from("arrow-button")),
            ))
            .w(px(24.0))
            .h(px(24.0))
            .rounded(px(12.0))
            .flex()
            .items_center()
            .justify_center()
            .child(glyph(self.direction, color, px(12.0)));

        if self.disabled {
            element = element.cursor_default();
        } else {
            element = element
                .cursor_pointer()
                .hover(move |this| this.bg(hover))
                .active(move |this| this.bg(pressed));
            if let Some(handler) = self.on_click {
                element = element.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }

        element
    }
}
