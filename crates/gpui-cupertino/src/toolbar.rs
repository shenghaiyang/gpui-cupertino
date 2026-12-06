use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::theme;
use crate::util::overlay;
use crate::{Glyph, glyph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarSize {
    Medium,
    XL,
}

impl ToolbarSize {
    fn button_size(self) -> f32 {
        match self {
            Self::Medium => 24.0,
            Self::XL => 36.0,
        }
    }

    fn padding(self) -> f32 {
        match self {
            Self::Medium => 2.0,
            Self::XL => 4.0,
        }
    }

    fn glyph_size(self) -> f32 {
        match self {
            Self::Medium => 16.0,
            Self::XL => 20.0,
        }
    }

    fn separator_height(self) -> f32 {
        match self {
            Self::Medium => 16.0,
            Self::XL => 20.0,
        }
    }
}

#[derive(IntoElement)]
pub struct Toolbar {
    leading: Vec<gpui::AnyElement>,
    center: Vec<gpui::AnyElement>,
    trailing: Vec<gpui::AnyElement>,
}

impl Toolbar {
    pub fn new() -> Self {
        Self {
            leading: Vec::new(),
            center: Vec::new(),
            trailing: Vec::new(),
        }
    }

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading.push(element.into_any_element());
        self
    }

    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center.push(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .h(px(36.0))
            .px(px(8.0))
            .gap(px(4.0))
            .flex()
            .items_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .children(self.leading),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .children(self.center),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .children(self.trailing),
            )
    }
}

#[derive(IntoElement)]
pub struct ToolbarButton {
    id: Option<SharedString>,
    glyph: Glyph,
    size: ToolbarSize,
    selected: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ToolbarButton {
    pub fn new(glyph: Glyph) -> Self {
        Self {
            id: None,
            glyph,
            size: ToolbarSize::Medium,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToolbarButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let size = self.size.button_size();
        let selected_background = if theme.appearance.is_dark() {
            rgb(0x141414)
        } else {
            rgb(0xE6E6E6)
        };
        let background = if self.selected {
            selected_background
        } else {
            gpui::rgba(0x00000000)
        };
        let hover = overlay(&theme, 0.08);
        let pressed = overlay(&theme, 0.16);
        let glyph_color = if self.disabled {
            theme.colors.tertiary_label
        } else {
            theme.colors.label
        };

        let mut element = div()
            .id(ElementId::Name(
                self.id
                    .unwrap_or_else(|| SharedString::from("toolbar-button")),
            ))
            .w(px(size))
            .h(px(size))
            .p(px(self.size.padding()))
            .rounded(px(size / 2.0))
            .bg(background)
            .flex()
            .items_center()
            .justify_center()
            .child(glyph(self.glyph, glyph_color, px(self.size.glyph_size())));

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
pub struct ToolbarSeparator {
    size: ToolbarSize,
}

impl ToolbarSeparator {
    pub fn new(size: ToolbarSize) -> Self {
        Self { size }
    }
}

impl RenderOnce for ToolbarSeparator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        div()
            .w(px(3.0))
            .px(px(1.0))
            .h(px(self.size.separator_height()))
            .child(div().w(px(1.0)).h_full().bg(overlay(&theme, 0.1)))
    }
}

#[derive(IntoElement)]
pub struct ToolbarButtonGroup {
    size: ToolbarSize,
    children: Vec<gpui::AnyElement>,
}

impl ToolbarButtonGroup {
    pub fn new(size: ToolbarSize) -> Self {
        Self {
            size,
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for ToolbarButtonGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .p(px(self.size.padding()))
            .gap(px(4.0))
            .flex()
            .items_center()
            .children(self.children)
    }
}
