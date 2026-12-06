use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{
    App, Context, ElementId, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, Rgba, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px, rgb, rgba,
};

use crate::button::control_label;
use crate::menu::{Menu, MenuItem, MenuSize};
use crate::toggle_metrics::ControlSize;
use crate::util::{SurfaceState, surface_fill};
use crate::{CupertinoText, CupertinoTheme, TextStyle, theme};
use crate::{Glyph, glyph, overlay_layer, positioned_overlay};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn next_id(prefix: &str) -> SharedString {
    SharedString::from(format!(
        "{prefix}-{}",
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

fn build_menu(
    id: &SharedString,
    items: &[SharedString],
    selected: Option<usize>,
    size: ControlSize,
    entity: Entity<PopUpButton>,
    handler: Option<SelectHandler>,
) -> Menu {
    let entries = items
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let entity = entity.clone();
            let handler = handler.clone();
            MenuItem::new(label.clone())
                .checked(selected == Some(index))
                .on_select(move |window, cx| {
                    entity.update(cx, |this, cx| {
                        this.selected = Some(index);
                        this.open = false;
                        if let Some(handler) = handler.clone() {
                            handler(index, window, cx);
                        }
                        cx.notify();
                    });
                })
        })
        .collect();
    Menu::new(entries)
        .id(SharedString::from(format!("{id}-menu")))
        .size(menu_size(size))
        .selection(selected.is_some())
}

fn menu_size(size: ControlSize) -> MenuSize {
    match size {
        ControlSize::Mini => MenuSize::Mini,
        ControlSize::Small => MenuSize::Small,
        ControlSize::Large | ControlSize::ExtraLarge | ControlSize::Medium => MenuSize::Regular,
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    height: f32,
    padding: f32,
    radius: f32,
    glyph: f32,
    label: TextStyle,
}

impl Metrics {
    fn new(size: ControlSize, glyph: f32) -> Self {
        let (height, padding, radius, label) = match size {
            ControlSize::Mini => (16.0, 7.0, 4.0, TextStyle::new(10.0, 13.0, 510.0)),
            ControlSize::Small => (20.0, 10.0, 5.0, TextStyle::new(11.0, 13.0, 510.0)),
            ControlSize::Medium => (24.0, 12.0, 6.0, control_label()),
            ControlSize::Large => (28.0, 14.0, 14.0, control_label()),
            ControlSize::ExtraLarge => (36.0, 18.0, 18.0, control_label()),
        };
        Self {
            height,
            padding,
            radius,
            glyph,
            label,
        }
    }
}

fn label_color(theme: &CupertinoTheme) -> Rgba {
    if theme.appearance.is_vibrant() {
        if theme.appearance.is_dark() {
            rgba(0xFFFFFFF5)
        } else {
            rgb(0x363636)
        }
    } else if theme.appearance.is_dark() {
        rgb(0xFFFFFF)
    } else {
        rgba(0x000000D9)
    }
}

fn disabled_label_color(theme: &CupertinoTheme) -> Rgba {
    if theme.appearance.is_vibrant() {
        if theme.appearance.is_dark() {
            rgb(0x4C4C4C)
        } else {
            rgb(0xB2B2B2)
        }
    } else if theme.appearance.is_dark() {
        rgba(0xFFFFFF40)
    } else {
        rgba(0x00000040)
    }
}

pub struct PopUpButton {
    id: SharedString,
    items: Vec<SharedString>,
    selected: Option<usize>,
    open: bool,
    disabled: bool,
    size: ControlSize,
    width: Option<Pixels>,
    on_select: Option<SelectHandler>,
}

impl PopUpButton {
    pub fn new(cx: &mut Context<Self>, items: Vec<SharedString>) -> Self {
        let _ = cx;
        Self {
            id: next_id("pop-up-button"),
            items,
            selected: None,
            open: false,
            disabled: false,
            size: ControlSize::Medium,
            width: None,
            on_select: None,
        }
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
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

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }
}

impl Render for PopUpButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size, popup_glyph(self.size));
        let label = self
            .selected
            .and_then(|index| self.items.get(index).cloned())
            .unwrap_or_else(|| SharedString::new_static("Select"));

        let mut trigger = div()
            .id(ElementId::Name(self.id.clone()))
            .h(px(metrics.height))
            .pl(px(metrics.padding))
            .rounded(px(metrics.radius))
            .bg(surface_fill(&theme, SurfaceState::Idle))
            .flex()
            .items_center()
            .text_style(metrics.label)
            .text_color(if self.disabled {
                disabled_label_color(&theme)
            } else {
                label_color(&theme)
            })
            .child(div().flex_1().min_w(px(0.0)).child(label))
            .child(
                div()
                    .w(px(metrics.height))
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(
                        Glyph::ChevronUpDown,
                        if self.disabled {
                            disabled_label_color(&theme)
                        } else {
                            label_color(&theme)
                        },
                        px(metrics.glyph),
                    )),
            );

        if let Some(width) = self.width {
            trigger = trigger.w(width);
        }

        if self.disabled {
            trigger = trigger
                .bg(surface_fill(&theme, SurfaceState::Disabled))
                .cursor_default();
        } else {
            let pressed = surface_fill(&theme, SurfaceState::Pressed);
            trigger = trigger
                .cursor_pointer()
                .active(move |this| this.bg(pressed))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }));
        }

        let menu = self.open.then(|| {
            let menu = build_menu(
                &self.id,
                &self.items,
                self.selected,
                self.size,
                cx.entity(),
                self.on_select.clone(),
            );
            overlay_layer(
                div()
                    .absolute()
                    .top(px(metrics.height + 2.0))
                    .left_0()
                    .child(menu),
            )
        });

        div().relative().child(trigger).children(menu)
    }
}

pub struct PulldownButton {
    id: SharedString,
    label: SharedString,
    items: Vec<SharedString>,
    open: bool,
    disabled: bool,
    size: ControlSize,
    width: Option<Pixels>,
    on_select: Option<SelectHandler>,
}

impl PulldownButton {
    pub fn new(
        cx: &mut Context<Self>,
        label: impl Into<SharedString>,
        items: Vec<SharedString>,
    ) -> Self {
        let _ = cx;
        Self {
            id: next_id("pulldown-button"),
            label: label.into(),
            items,
            open: false,
            disabled: false,
            size: ControlSize::Medium,
            width: None,
            on_select: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Render for PulldownButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size, pulldown_glyph(self.size));

        let mut trigger = div()
            .id(ElementId::Name(self.id.clone()))
            .h(px(metrics.height))
            .pl(px(metrics.padding))
            .rounded(px(metrics.radius))
            .bg(surface_fill(&theme, SurfaceState::Idle))
            .flex()
            .items_center()
            .text_style(metrics.label)
            .text_color(if self.disabled {
                disabled_label_color(&theme)
            } else {
                label_color(&theme)
            })
            .child(div().flex_1().min_w(px(0.0)).child(self.label.clone()))
            .child(
                div()
                    .w(px(metrics.height))
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(
                        Glyph::ChevronDown,
                        if self.disabled {
                            disabled_label_color(&theme)
                        } else {
                            label_color(&theme)
                        },
                        px(metrics.glyph),
                    )),
            );

        if let Some(width) = self.width {
            trigger = trigger.w(width);
        }

        if self.disabled {
            trigger = trigger
                .bg(surface_fill(&theme, SurfaceState::Disabled))
                .cursor_default();
        } else {
            let pressed = surface_fill(&theme, SurfaceState::Pressed);
            trigger = trigger
                .cursor_pointer()
                .active(move |this| this.bg(pressed))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }));
        }

        let entries = self
            .items
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let handler = self.on_select.clone();
                MenuItem::new(label.clone()).on_select(move |window, cx| {
                    if let Some(handler) = handler.clone() {
                        handler(index, window, cx);
                    }
                })
            })
            .collect::<Vec<_>>();

        let menu = self.open.then(|| {
            overlay_layer(
                div()
                    .absolute()
                    .top(px(metrics.height + 2.0))
                    .left_0()
                    .child(
                        Menu::new(entries)
                            .id(SharedString::from(format!("{}-menu", self.id)))
                            .size(menu_size(self.size)),
                    ),
            )
        });

        div().relative().child(trigger).children(menu)
    }
}

fn popup_glyph(size: ControlSize) -> f32 {
    match size {
        ControlSize::Mini => 11.0,
        ControlSize::Small => 13.0,
        ControlSize::Medium | ControlSize::Large | ControlSize::ExtraLarge => 16.0,
    }
}

fn pulldown_glyph(size: ControlSize) -> f32 {
    match size {
        ControlSize::Mini => 10.0,
        ControlSize::Small => 11.0,
        ControlSize::Medium => 12.0,
        ControlSize::Large | ControlSize::ExtraLarge => 16.0,
    }
}

pub struct ContextMenu {
    id: SharedString,
    items: Vec<SharedString>,
    open: bool,
    position: Point<Pixels>,
    on_select: Option<SelectHandler>,
    child: Box<dyn Fn() -> gpui::AnyElement>,
}

impl ContextMenu {
    pub fn new(
        cx: &mut Context<Self>,
        items: Vec<SharedString>,
        child: impl Fn() -> gpui::AnyElement + 'static,
    ) -> Self {
        let _ = cx;
        Self {
            id: next_id("context-menu"),
            items,
            open: false,
            position: Point::default(),
            on_select: None,
            child: Box::new(child),
        }
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Render for ContextMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self
            .items
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let handler = self.on_select.clone();
                MenuItem::new(label.clone()).on_select(move |window, cx| {
                    if let Some(handler) = handler.clone() {
                        handler(index, window, cx);
                    }
                })
            })
            .collect::<Vec<_>>();

        let menu = self.open.then(|| {
            positioned_overlay(
                self.position,
                Menu::new(entries).id(SharedString::from(format!("{}-menu", self.id))),
            )
        });

        div()
            .id(ElementId::Name(self.id.clone()))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.open = true;
                    this.position = event.position;
                    cx.notify();
                }),
            )
            .child((self.child)())
            .children(menu)
    }
}
