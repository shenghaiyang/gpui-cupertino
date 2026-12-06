use std::rc::Rc;

use gpui::{
    App, BoxShadow, InteractiveElement, IntoElement, ParentElement, Pixels, Point, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, anchored, deferred, div, px, rgb,
};

use crate::button::control_label;
use crate::util::overlay;
use crate::{CupertinoText, CupertinoTheme, theme};

pub fn overlay_layer(child: impl IntoElement) -> impl IntoElement {
    deferred(anchored().snap_to_window_with_margin(px(8.0)).child(child)).with_priority(1)
}

pub fn positioned_overlay(position: Point<Pixels>, child: impl IntoElement) -> impl IntoElement {
    deferred(
        anchored()
            .position(position)
            .snap_to_window_with_margin(px(8.0))
            .child(child),
    )
    .with_priority(1)
}

fn window_background(theme: &CupertinoTheme) -> gpui::Rgba {
    if theme.appearance.is_dark() {
        rgb(0x1E1E1E)
    } else {
        rgb(0xFFFFFF)
    }
}

fn card_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(8.0), gpui::rgba(0x00000059).into()).blur_radius(px(48.0))]
}

#[derive(IntoElement)]
pub struct Popover {
    child: gpui::AnyElement,
}

impl Popover {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let glass = theme.glass.medium;
        div()
            .rounded(px(12.0))
            .bg(glass.fill)
            .border_1()
            .border_color(glass.highlight)
            .shadow(card_shadow())
            .child(self.child)
    }
}

#[derive(IntoElement)]
pub struct Sheet {
    child: gpui::AnyElement,
}

impl Sheet {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let mut element = div()
            .rounded(px(16.0))
            .bg(window_background(&theme))
            .shadow(card_shadow())
            .child(self.child);
        if theme.appearance.is_dark() {
            element = element.border_1().border_color(gpui::rgba(0xFFFFFF33));
        }
        element
    }
}

#[derive(IntoElement)]
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for Tooltip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(6.0))
            .bg(rgb(0xF5F5F5))
            .text_style(crate::TextStyle::new(11.0, 13.0, 510.0))
            .text_color(rgb(0x1A1A1A))
            .shadow(vec![
                BoxShadow::new(px(0.0), px(2.0), gpui::rgba(0x00000033).into())
                    .blur_radius(px(8.0)),
            ])
            .child(self.text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertButtonStyle {
    Primary,
    Secondary,
    Destructive,
}

pub struct AlertButton {
    label: SharedString,
    style: AlertButtonStyle,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl AlertButton {
    pub fn new(label: impl Into<SharedString>, style: AlertButtonStyle) -> Self {
        Self {
            label: label.into(),
            style,
            on_click: None,
        }
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertLayout {
    Stacked,
    SideBySide,
}

#[derive(IntoElement)]
pub struct Alert {
    title: SharedString,
    message: SharedString,
    buttons: Vec<AlertButton>,
    layout: AlertLayout,
}

impl Alert {
    pub fn new(title: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            buttons: Vec::new(),
            layout: AlertLayout::Stacked,
        }
    }

    pub fn button(mut self, button: AlertButton) -> Self {
        self.buttons.push(button);
        self
    }

    pub fn layout(mut self, layout: AlertLayout) -> Self {
        self.layout = layout;
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let accent = theme.colors.system_accent();
        let destructive = theme.colors.accent_color(crate::AccentColor::Red);
        let white = rgb(0xFFFFFF);

        let buttons = self.buttons.into_iter().map(|button| {
            let (background, label_color) = match button.style {
                AlertButtonStyle::Primary => (accent, white),
                AlertButtonStyle::Secondary => {
                    if theme.appearance.is_dark() {
                        (overlay(&theme, 0.12), theme.colors.label)
                    } else {
                        (rgb(0xE6E6E6), theme.colors.label)
                    }
                }
                AlertButtonStyle::Destructive => (gpui::rgba(0x00000000), destructive),
            };
            let id = gpui::ElementId::Name(button.label.clone());
            let mut element = div()
                .id(id)
                .h(px(28.0))
                .px(px(8.0))
                .rounded(px(14.0))
                .bg(background)
                .text_color(label_color)
                .text_style(control_label())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(button.label);
            if let Some(handler) = button.on_click {
                element = element.on_click(move |_, window, cx| handler(window, cx));
            }
            element
        });

        let button_container = match self.layout {
            AlertLayout::Stacked => div().flex().flex_col().gap(px(8.0)).children(buttons),
            AlertLayout::SideBySide => div().flex().gap(px(8.0)).children(buttons),
        };

        div()
            .w(px(260.0))
            .pt(px(20.0))
            .px(px(16.0))
            .pb(px(16.0))
            .gap(px(14.0))
            .rounded(px(10.0))
            .bg(window_background(&theme))
            .shadow(card_shadow())
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .text_style(theme.typography.headline.regular)
                    .text_color(theme.colors.label)
                    .child(self.title),
            )
            .child(
                div()
                    .text_style(theme.typography.body.regular)
                    .text_color(theme.colors.secondary_label)
                    .child(self.message),
            )
            .child(button_container)
    }
}

#[derive(IntoElement)]
pub struct Notification {
    title: SharedString,
    message: SharedString,
    actions: Vec<AlertButton>,
}

impl Notification {
    pub fn new(title: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            actions: Vec::new(),
        }
    }

    pub fn action(mut self, action: AlertButton) -> Self {
        self.actions.push(action);
        self
    }
}

impl RenderOnce for Notification {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let accent = theme.colors.system_accent();
        let destructive = theme.colors.accent_color(crate::AccentColor::Red);
        let white = rgb(0xFFFFFF);

        let actions = self.actions.into_iter().map(|action| {
            let (background, label_color) = match action.style {
                AlertButtonStyle::Primary => (accent, white),
                AlertButtonStyle::Secondary => (overlay(&theme, 0.12), theme.colors.label),
                AlertButtonStyle::Destructive => (gpui::rgba(0x00000000), destructive),
            };
            let id = gpui::ElementId::Name(action.label.clone());
            let mut element = div()
                .id(id)
                .h(px(28.0))
                .px(px(8.0))
                .rounded(px(14.0))
                .bg(background)
                .text_color(label_color)
                .text_style(control_label())
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(action.label);
            if let Some(handler) = action.on_click {
                element = element.on_click(move |_, window, cx| handler(window, cx));
            }
            element
        });

        div()
            .w(px(344.0))
            .pt(px(12.0))
            .px(px(10.0))
            .pb(px(14.0))
            .gap(px(8.0))
            .rounded(px(12.0))
            .bg(window_background(&theme))
            .shadow(card_shadow())
            .flex()
            .flex_col()
            .child(
                div()
                    .text_style(theme.typography.headline.regular)
                    .text_color(theme.colors.label)
                    .child(self.title),
            )
            .child(
                div()
                    .text_style(theme.typography.body.regular)
                    .text_color(theme.colors.secondary_label)
                    .child(self.message),
            )
            .child(div().flex().gap(px(8.0)).children(actions))
    }
}
