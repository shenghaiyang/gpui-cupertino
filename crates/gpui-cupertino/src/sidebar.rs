use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::util::{overlay, transparent};
use crate::{CupertinoText, TextStyle, theme};
use crate::{Glyph, glyph};

const ROW_INSET: f32 = 4.0;
const ROW_TRAILING_INSET: f32 = 6.0;
const ROW_GAP: f32 = 4.0;
const LEVEL_INDENT: f32 = 12.0;
const SIDEBAR_INSET: f32 = 10.0;
const SECTION_SPACING: f32 = 14.0;
const SELECTED_ALPHA: f32 = 0.055;
const SELECTED_INACTIVE_ALPHA: f32 = 0.03;
const HOVER_ALPHA: f32 = 0.04;
const HOVER_SELECTED_ALPHA: f32 = 0.075;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarSize {
    Small,
    Medium,
    Large,
}

impl SidebarSize {
    pub const ALL: [SidebarSize; 3] = [Self::Small, Self::Medium, Self::Large];

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    fn metrics(self) -> Metrics {
        match self {
            Self::Small => Metrics {
                row_height: 24.0,
                radius: 8.0,
                disclosure: 12.0,
                icon: 16.0,
                chevron: 9.0,
                title: TextStyle::new(11.0, 14.0, 510.0),
                folder_title: TextStyle::new(11.0, 14.0, 510.0),
                detail: TextStyle::new(11.0, 14.0, 510.0),
                header_height: 18.0,
                header_title: TextStyle::new(11.0, 14.0, 700.0),
            },
            Self::Medium => Metrics {
                row_height: 32.0,
                radius: 8.0,
                disclosure: 16.0,
                icon: 20.0,
                chevron: 10.0,
                title: TextStyle::new(13.0, 16.0, 400.0),
                folder_title: TextStyle::new(13.0, 16.0, 510.0),
                detail: TextStyle::new(13.0, 16.0, 510.0),
                header_height: 18.0,
                header_title: TextStyle::new(11.0, 14.0, 700.0),
            },
            Self::Large => Metrics {
                row_height: 40.0,
                radius: 8.0,
                disclosure: 16.0,
                icon: 24.0,
                chevron: 10.0,
                title: TextStyle::new(15.0, 20.0, 400.0),
                folder_title: TextStyle::new(15.0, 20.0, 510.0),
                detail: TextStyle::new(15.0, 20.0, 510.0),
                header_height: 20.0,
                header_title: TextStyle::new(13.0, 16.0, 700.0),
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    row_height: f32,
    radius: f32,
    disclosure: f32,
    icon: f32,
    chevron: f32,
    title: TextStyle,
    folder_title: TextStyle,
    detail: TextStyle,
    header_height: f32,
    header_title: TextStyle,
}

#[derive(IntoElement)]
pub struct Sidebar {
    width: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            width: None,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let mut element = div()
            .bg(theme.materials.thick)
            .px(px(SIDEBAR_INSET))
            .pb(px(SIDEBAR_INSET))
            .h_full()
            .flex()
            .flex_col()
            .children(self.children);
        if let Some(width) = self.width {
            element = element.w(width);
        }
        element
    }
}

#[derive(IntoElement)]
pub struct SidebarSection {
    header: AnyElement,
    children: Vec<AnyElement>,
}

impl SidebarSection {
    pub fn new(header: impl IntoElement) -> Self {
        Self {
            header: header.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for SidebarSection {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .pb(px(SECTION_SPACING))
            .flex()
            .flex_col()
            .child(self.header)
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct SidebarSectionHeader {
    title: SharedString,
    size: SidebarSize,
    trailing: Option<AnyElement>,
}

impl SidebarSectionHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: SidebarSize::Medium,
            trailing: None,
        }
    }

    pub fn size(mut self, size: SidebarSize) -> Self {
        self.size = size;
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

impl RenderOnce for SidebarSectionHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = self.size.metrics();
        div()
            .h(px(metrics.header_height))
            .pl(px(ROW_INSET))
            .pr(px(ROW_TRAILING_INSET))
            .gap(px(ROW_GAP))
            .flex()
            .items_center()
            .text_style(metrics.header_title)
            .text_color(theme.colors.tertiary_label)
            .child(div().flex_1().min_w(px(0.0)).truncate().child(self.title))
            .children(
                self.trailing
                    .map(|trailing| div().flex_none().child(trailing)),
            )
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SidebarItem {
    id: Option<SharedString>,
    label: SharedString,
    size: SidebarSize,
    level: usize,
    selected: bool,
    disabled: bool,
    expanded: Option<bool>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
    on_disclosure_click: Option<ClickHandler>,
}

impl SidebarItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            label: label.into(),
            size: SidebarSize::Medium,
            level: 0,
            selected: false,
            disabled: false,
            expanded: None,
            leading: None,
            trailing: None,
            on_click: None,
            on_disclosure_click: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: SidebarSize) -> Self {
        self.size = size;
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn on_disclosure_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_disclosure_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = self.size.metrics();
        let active = window.is_window_active();

        let background = if self.selected {
            overlay(
                &theme,
                if active {
                    SELECTED_ALPHA
                } else {
                    SELECTED_INACTIVE_ALPHA
                },
            )
        } else {
            transparent()
        };
        let hover = overlay(
            &theme,
            if self.selected {
                HOVER_SELECTED_ALPHA
            } else {
                HOVER_ALPHA
            },
        );
        let label_color = if self.disabled {
            theme.colors.tertiary_label
        } else if active {
            theme.colors.label
        } else {
            theme.colors.secondary_label
        };
        let detail_color = if self.disabled || !active {
            theme.colors.tertiary_label
        } else {
            theme.colors.secondary_label
        };

        let base_id = self.id.unwrap_or_else(|| self.label.clone());
        let mut row = div()
            .id(ElementId::Name(base_id.clone()))
            .h(px(metrics.row_height))
            .pl(px(ROW_INSET + self.level as f32 * LEVEL_INDENT))
            .pr(px(ROW_TRAILING_INSET))
            .gap(px(ROW_GAP))
            .rounded(px(metrics.radius))
            .bg(background)
            .flex()
            .items_center()
            .text_style(if self.expanded.is_some() {
                metrics.folder_title
            } else {
                metrics.title
            })
            .text_color(label_color);

        let mut disclosure = div()
            .id(ElementId::Name(SharedString::from(format!(
                "{base_id}-disclosure"
            ))))
            .w(px(metrics.disclosure))
            .h_full()
            .flex_none()
            .flex()
            .items_center()
            .justify_center();

        if let Some(expanded) = self.expanded {
            let kind = if expanded {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            };
            disclosure = disclosure.child(glyph(
                kind,
                theme.colors.tertiary_label,
                px(metrics.chevron),
            ));
            if let Some(handler) = self.on_disclosure_click
                && !self.disabled
            {
                disclosure = disclosure
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        handler(event, window, cx);
                    });
            }
        }

        row = row.child(disclosure);

        if let Some(leading) = self.leading {
            row = row.child(
                div()
                    .w(px(metrics.icon))
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(leading),
            );
        }

        row = row
            .child(div().flex_1().min_w(px(0.0)).truncate().child(self.label))
            .children(self.trailing.map(|trailing| {
                div()
                    .flex_none()
                    .text_style(metrics.detail)
                    .text_color(detail_color)
                    .child(trailing)
            }));

        if self.disabled {
            row = row.cursor_default();
        } else {
            row = row.cursor_pointer().hover(move |this| this.bg(hover));
            if let Some(handler) = self.on_click {
                row = row.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }

        row
    }
}
