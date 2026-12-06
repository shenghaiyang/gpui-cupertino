use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::util::overlay;
use crate::{CupertinoText, theme};
use crate::{Glyph, glyph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(IntoElement)]
pub struct List {
    children: Vec<gpui::AnyElement>,
}

impl List {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for List {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().flex().flex_col().children(self.children)
    }
}

#[derive(IntoElement)]
pub struct ListRow {
    id: Option<SharedString>,
    label: SharedString,
    level: usize,
    selected: bool,
    window_active: bool,
    alternating: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ListRow {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            label: label.into(),
            level: 0,
            selected: false,
            window_active: true,
            alternating: false,
            on_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn window_active(mut self, window_active: bool) -> Self {
        self.window_active = window_active;
        self
    }

    pub fn alternating(mut self, alternating: bool) -> Self {
        self.alternating = alternating;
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

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let (background, text_color) = if self.selected && self.window_active {
            (rgb(0x0165E2), rgb(0xFFFFFF))
        } else if self.selected {
            (overlay(&theme, 0.14), theme.colors.label)
        } else if self.alternating {
            (overlay(&theme, 0.05), theme.colors.label)
        } else {
            (gpui::rgba(0x00000000), theme.colors.label)
        };

        let mut element = div()
            .id(ElementId::Name(
                self.id.unwrap_or_else(|| self.label.clone()),
            ))
            .h(px(20.0))
            .pl(px(self.level as f32 * 15.0))
            .pr(px(8.0))
            .gap(px(4.0))
            .rounded(px(8.0))
            .bg(background)
            .flex()
            .items_center()
            .text_style(theme.typography.body.regular)
            .text_color(text_color)
            .child(self.label);

        if let Some(handler) = self.on_click {
            element = element
                .cursor_pointer()
                .on_click(move |event, window, cx| handler(event, window, cx));
        }

        element
    }
}

#[derive(IntoElement)]
pub struct ColumnHeader {
    title: SharedString,
    first: bool,
    selected: bool,
    sort: Option<SortOrder>,
}

impl ColumnHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            first: false,
            selected: false,
            sort: None,
        }
    }

    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn sort(mut self, sort: Option<SortOrder>) -> Self {
        self.sort = sort;
        self
    }
}

impl RenderOnce for ColumnHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        div()
            .h(px(19.0))
            .pl(px(if self.first { 50.0 } else { 8.0 }))
            .pr(px(6.0))
            .border_b_1()
            .border_color(overlay(&theme, 0.1))
            .flex()
            .items_center()
            .gap(px(4.0))
            .text_style(theme.typography.footnote.regular)
            .text_color(if self.selected {
                theme.colors.label
            } else {
                theme.colors.secondary_label
            })
            .child(div().flex_1().child(self.title))
            .children(self.sort.map(|order| SortIndicator::new(order)))
    }
}

#[derive(IntoElement)]
pub struct SortIndicator {
    order: SortOrder,
}

impl SortIndicator {
    pub fn new(order: SortOrder) -> Self {
        Self { order }
    }
}

impl RenderOnce for SortIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let (up_color, down_color) = match self.order {
            SortOrder::Ascending => (theme.colors.label, theme.colors.tertiary_label),
            SortOrder::Descending => (theme.colors.tertiary_label, theme.colors.label),
        };
        div()
            .w(px(13.0))
            .h(px(19.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(glyph(Glyph::ChevronUp, up_color, px(9.0)))
            .child(glyph(Glyph::ChevronDown, down_color, px(9.0)))
    }
}
