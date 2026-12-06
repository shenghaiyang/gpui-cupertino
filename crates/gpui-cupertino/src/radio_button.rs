use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::button::control_label;
use crate::toggle_metrics::{ControlSize, control_colors};
use crate::{CupertinoText, theme};

type ChangeHandler = Box<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioState {
    Unchecked,
    Checked,
    Mixed,
}

#[derive(IntoElement)]
pub struct RadioButton {
    id: Option<SharedString>,
    state: RadioState,
    disabled: bool,
    label: Option<SharedString>,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl RadioButton {
    pub fn new(selected: bool) -> Self {
        Self {
            id: None,
            state: if selected {
                RadioState::Checked
            } else {
                RadioState::Unchecked
            },
            disabled: false,
            label: None,
            size: ControlSize::Medium,
            on_change: None,
        }
    }

    pub fn state(mut self, state: RadioState) -> Self {
        self.state = state;
        self
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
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

    pub fn on_change(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for RadioButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let id = self
            .id
            .clone()
            .unwrap_or_else(|| self.label.clone().unwrap_or_else(|| "radio".into()));
        let size = self.size.checkbox_size();
        let gap = self.size.radio_gap();
        let selected = self.state != RadioState::Unchecked;
        let (background, glyph_color) =
            control_colors(&theme, selected, false, false, self.disabled);

        let mut element = div()
            .id(ElementId::Name(id))
            .flex()
            .items_center()
            .gap(px(gap))
            .child(circle_element(size, background, glyph_color, self.state));

        if let Some(label) = self.label {
            let color = if self.disabled {
                theme.colors.tertiary_label
            } else {
                theme.colors.label
            };
            element = element.child(
                div()
                    .text_style(control_label())
                    .text_color(color)
                    .child(label),
            );
        }

        if self.disabled {
            element = element.cursor_default();
        } else {
            element = element.cursor_pointer();
            if let Some(handler) = self.on_change {
                element = element.on_click(move |_, window, cx| handler(window, cx));
            }
        }

        element
    }
}

fn circle_element(
    size: f32,
    background: Rgba,
    glyph_color: Rgba,
    state: RadioState,
) -> impl IntoElement {
    let mut element = div()
        .w(px(size))
        .h(px(size))
        .rounded(px(size / 2.0))
        .bg(background)
        .flex()
        .items_center()
        .justify_center();

    element = match state {
        RadioState::Unchecked => element,
        RadioState::Checked => {
            let dot = size * 0.3;
            element.child(
                div()
                    .w(px(dot))
                    .h(px(dot))
                    .rounded(px(dot / 2.0))
                    .bg(glyph_color),
            )
        }
        RadioState::Mixed => element.child(
            div()
                .w(px(size * 0.40625))
                .h(px(size * 0.125))
                .rounded(px(size * 0.0625))
                .bg(glyph_color),
        ),
    };

    element
}
