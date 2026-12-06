use gpui::{
    App, BoxShadow, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
    rgb, rgba,
};

use crate::{CupertinoText, theme};

fn card_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(8.0), rgba(0x00000059).into()).blur_radius(px(48.0))]
}

#[derive(IntoElement)]
pub struct WindowFrame {
    child: gpui::AnyElement,
}

impl WindowFrame {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let mut element = div()
            .rounded(px(16.0))
            .bg(theme.colors.window_background)
            .shadow(card_shadow())
            .overflow_hidden()
            .child(self.child);
        if theme.appearance.is_dark() {
            element = element.border_1().border_color(rgba(0xFFFFFF33));
        }
        element
    }
}

#[derive(IntoElement)]
pub struct Titlebar {
    title: SharedString,
    leading: Option<gpui::AnyElement>,
    trailing: Option<gpui::AnyElement>,
}

impl Titlebar {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            leading: None,
            trailing: None,
        }
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

impl RenderOnce for Titlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        div()
            .h(px(30.0))
            .px(px(8.0))
            .gap(px(3.0))
            .flex()
            .items_center()
            .children(self.leading)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_style(theme.typography.headline.regular)
                    .text_color(theme.colors.label)
                    .child(self.title),
            )
            .children(self.trailing)
    }
}

#[derive(IntoElement)]
pub struct WindowControls {
    active: bool,
    utility: bool,
}

impl WindowControls {
    pub fn new(active: bool) -> Self {
        Self {
            active,
            utility: false,
        }
    }

    pub fn utility(mut self, utility: bool) -> Self {
        self.utility = utility;
        self
    }
}

impl RenderOnce for WindowControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let colors = if self.active {
            [rgb(0xFF5F57), rgb(0xFEBC2E), rgb(0x28C840)]
        } else {
            [rgb(0x808080), rgb(0x808080), rgb(0x808080)]
        };
        let (size, gap) = if self.utility {
            (px(10.0), px(7.0))
        } else {
            (px(12.0), px(9.0))
        };

        div()
            .flex()
            .items_center()
            .gap(gap)
            .pr(px(8.0))
            .children(colors.into_iter().map(|color| {
                div()
                    .w(size)
                    .h(size)
                    .rounded(size / 2.0)
                    .bg(color)
                    .border_1()
                    .border_color(rgba(0x00000026))
            }))
    }
}
