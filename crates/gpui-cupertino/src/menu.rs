use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{
    App, BoxShadow, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    Rgba, SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba, svg,
};

use crate::{CupertinoText, CupertinoTheme, TextStyle, theme};
use crate::{Glyph, glyph_inherit};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuSize {
    Mini,
    Small,
    Regular,
}

impl MenuSize {
    pub const ALL: [MenuSize; 3] = [Self::Mini, Self::Small, Self::Regular];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mini => "Mini",
            Self::Small => "Small",
            Self::Regular => "Regular",
        }
    }
}

pub struct MenuItem {
    label: SharedString,
    shortcut: Option<SharedString>,
    disabled: bool,
    checked: bool,
    separator_before: bool,
    header: bool,
    submenu: bool,
    icon: Option<&'static [u8]>,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            disabled: false,
            checked: false,
            separator_before: false,
            header: false,
            submenu: false,
            icon: None,
            on_select: None,
        }
    }

    pub fn header(label: impl Into<SharedString>) -> Self {
        Self {
            header: true,
            ..Self::new(label)
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn separator_before(mut self, separator_before: bool) -> Self {
        self.separator_before = separator_before;
        self
    }

    pub fn submenu(mut self, submenu: bool) -> Self {
        self.submenu = submenu;
        self
    }

    pub fn icon(mut self, data: &'static [u8]) -> Self {
        self.icon = Some(data);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    item_height: f32,
    header_height: f32,
    separator_height: f32,
    row_padding: f32,
    symbol_width: f32,
    label: TextStyle,
    shortcut: TextStyle,
    header: TextStyle,
}

impl Metrics {
    fn new(size: MenuSize) -> Self {
        match size {
            MenuSize::Mini => Self {
                item_height: 19.0,
                header_height: 19.0,
                separator_height: 11.0,
                row_padding: 7.0,
                symbol_width: 7.0,
                label: TextStyle::new(9.0, 11.0, 510.0),
                shortcut: TextStyle::new(10.0, 11.0, 510.0),
                header: TextStyle::new(10.0, 13.0, 700.0),
            },
            MenuSize::Small => Self {
                item_height: 22.0,
                header_height: 22.0,
                separator_height: 11.5,
                row_padding: 9.0,
                symbol_width: 9.0,
                label: TextStyle::new(11.0, 13.0, 510.0),
                shortcut: TextStyle::new(11.0, 13.0, 510.0),
                header: TextStyle::new(11.0, 14.0, 700.0),
            },
            MenuSize::Regular => Self {
                item_height: 24.0,
                header_height: 24.0,
                separator_height: 11.0,
                row_padding: 11.0,
                symbol_width: 11.0,
                label: TextStyle::new(13.0, 16.0, 510.0),
                shortcut: TextStyle::new(13.0, 16.0, 510.0),
                header: TextStyle::new(13.0, 16.0, 700.0),
            },
        }
    }

    fn min_width(self) -> f32 {
        160.0 + (self.row_padding + 5.0) * 2.0
    }
}

struct Palette {
    fill: Rgba,
    label: Rgba,
    disabled: Rgba,
    shortcut: Rgba,
    header: Rgba,
    separator: Rgba,
    highlight: Rgba,
    highlight_label: Rgba,
    shadow: Vec<BoxShadow>,
}

fn palette(theme: &CupertinoTheme) -> Palette {
    let dark = theme.appearance.is_dark();
    let highlight = theme.colors.system_accent();
    Palette {
        fill: if dark { rgb(0x3C3C3C) } else { rgb(0xF1F1F1) },
        label: if dark {
            rgba(0xFFFFFFF5)
        } else {
            rgb(0x363636)
        },
        disabled: if dark { rgb(0x4C4C4C) } else { rgb(0xB2B2B2) },
        shortcut: if dark { rgb(0x4C4C4C) } else { rgb(0xB2B2B2) },
        header: if dark { rgb(0x8A8A8A) } else { rgb(0x737373) },
        separator: if dark {
            rgba(0xFFFFFF14)
        } else {
            rgba(0x00000012)
        },
        highlight,
        highlight_label: rgb(0xFFFFFF),
        shadow: vec![
            BoxShadow::new(px(0.0), px(4.0), rgba(0x0000004D).into()).blur_radius(px(24.0)),
            BoxShadow::new(
                px(0.0),
                px(0.0),
                rgba(if dark { 0x000000CC } else { 0x00000033 }).into(),
            )
            .spread_radius(px(0.5)),
            BoxShadow::new(px(0.0), px(-0.5), rgba(0x262626FF).into()).inset(),
            BoxShadow::new(px(0.0), px(0.5), rgba(0x262626FF).into()).inset(),
            BoxShadow::new(
                px(0.0),
                px(0.0),
                rgba(if dark { 0x66666666 } else { 0x66666626 }).into(),
            )
            .spread_radius(px(1.0))
            .inset(),
        ],
    }
}

#[derive(IntoElement)]
pub struct Menu {
    id: Option<SharedString>,
    items: Vec<MenuItem>,
    width: Option<Pixels>,
    size: MenuSize,
    selection: bool,
}

impl Menu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self {
            id: None,
            items,
            width: None,
            size: MenuSize::Regular,
            selection: false,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn size(mut self, size: MenuSize) -> Self {
        self.size = size;
        self
    }

    pub fn selection(mut self, selection: bool) -> Self {
        self.selection = selection;
        self
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size);
        let palette = palette(&theme);
        let base_id = self.id.unwrap_or_else(|| {
            SharedString::from(format!("menu-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)))
        });
        let selection = self.selection || self.items.iter().any(|item| item.checked);

        let mut container = div()
            .id(ElementId::Name(base_id.clone()))
            .min_w(px(metrics.min_width()))
            .p(px(5.0))
            .rounded(px(12.0))
            .bg(palette.fill)
            .shadow(palette.shadow.clone())
            .flex()
            .flex_col();

        if let Some(width) = self.width {
            container = container.w(width);
        }

        container.children(
            self.items.into_iter().enumerate().map(|(index, item)| {
                render_item(&metrics, &palette, &base_id, index, item, selection)
            }),
        )
    }
}

fn render_item(
    metrics: &Metrics,
    palette: &Palette,
    base_id: &SharedString,
    index: usize,
    item: MenuItem,
    selection: bool,
) -> gpui::AnyElement {
    let mut column = div().flex().flex_col();
    if item.separator_before {
        column = column.child(
            div()
                .h(px(metrics.separator_height))
                .px(px(metrics.row_padding))
                .flex()
                .items_center()
                .child(div().w_full().h(px(1.0)).bg(palette.separator)),
        );
    }

    if item.header {
        return column
            .child(
                div()
                    .h(px(metrics.header_height))
                    .px(px(metrics.row_padding))
                    .flex()
                    .items_center()
                    .text_style(metrics.header)
                    .text_color(palette.header)
                    .child(item.label),
            )
            .into_any_element();
    }

    let group = if item.disabled {
        SharedString::from(format!("{base_id}-disabled-{index}"))
    } else {
        SharedString::from(format!("{base_id}-item-{index}"))
    };
    let label = if item.disabled {
        palette.disabled
    } else {
        palette.label
    };
    let shortcut_color = if item.disabled {
        palette.disabled
    } else {
        palette.shortcut
    };
    let highlight = palette.highlight;
    let highlight_label = palette.highlight_label;

    let mut row = div()
        .id(ElementId::Name(group.clone()))
        .h(px(metrics.item_height))
        .w_full()
        .px(px(metrics.row_padding))
        .rounded(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_style(metrics.label)
        .text_color(label);

    if !item.disabled {
        row = row.group(group.clone());
    }

    if selection {
        row = row.child(
            div()
                .w(px(4.0))
                .flex_none()
                .children(
                    item.checked
                        .then(|| glyph_inherit(Glyph::Check, px(12.0)).into_any_element()),
                )
                .group_hover(group.clone(), move |style| {
                    style.text_color(highlight_label)
                }),
        );
    }

    let symbol = match item.icon {
        Some(data) => svg()
            .data(data)
            .size(px(metrics.symbol_width + 2.0))
            .text_color(label)
            .group_hover(group.clone(), move |style| {
                style.text_color(highlight_label)
            })
            .into_any_element(),
        None => div()
            .w(px(metrics.symbol_width))
            .h_full()
            .into_any_element(),
    };
    row = row.child(symbol);

    let trailing = if let Some(shortcut) = item.shortcut.clone() {
        div()
            .text_style(metrics.shortcut)
            .text_color(shortcut_color)
            .group_hover(group.clone(), move |style| {
                style.text_color(highlight_label)
            })
            .child(shortcut)
            .into_any_element()
    } else if item.submenu {
        div()
            .flex_none()
            .child(glyph_inherit(
                Glyph::ChevronRight,
                px(metrics.symbol_width + 5.0),
            ))
            .into_any_element()
    } else {
        div().into_any_element()
    };

    row = row
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .child(item.label)
                .group_hover(group.clone(), move |style| {
                    style.text_color(highlight_label)
                }),
        )
        .child(trailing);

    if item.disabled {
        row = row.cursor_default();
    } else {
        row = row.cursor_pointer().hover(move |this| this.bg(highlight));
        if let Some(handler) = item.on_select {
            row = row.on_click(move |_, window, cx| handler(window, cx));
        }
    }

    column.child(row).into_any_element()
}
