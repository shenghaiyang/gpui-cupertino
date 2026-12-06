use gpui::{
    App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point,
    px,
};

use crate::button::control_label;
use crate::toggle_metrics::{ControlSize, control_colors};
use crate::{CupertinoText, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxState {
    Off,
    On,
    Mixed,
}

type ChangeHandler = Box<dyn Fn(CheckboxState, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: Option<SharedString>,
    state: CheckboxState,
    disabled: bool,
    label: Option<SharedString>,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    pub fn new(state: CheckboxState) -> Self {
        Self {
            id: None,
            state,
            disabled: false,
            label: None,
            size: ControlSize::Medium,
            on_change: None,
        }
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

    pub fn on_change(
        mut self,
        handler: impl Fn(CheckboxState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let id = self
            .id
            .clone()
            .unwrap_or_else(|| self.label.clone().unwrap_or_else(|| "checkbox".into()));
        let size = self.size.checkbox_size();
        let gap = self.size.checkbox_gap();
        let selected = self.state != CheckboxState::Off;
        let (background, glyph_color) =
            control_colors(&theme, selected, false, false, self.disabled);

        let mut element = div()
            .id(ElementId::Name(id))
            .flex()
            .items_center()
            .gap(px(gap))
            .child(box_element(size, background, glyph_color, self.state));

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
                let next = match self.state {
                    CheckboxState::Off => CheckboxState::On,
                    CheckboxState::On => CheckboxState::Off,
                    CheckboxState::Mixed => CheckboxState::On,
                };
                element = element.on_click(move |_, window, cx| handler(next, window, cx));
            }
        }

        element
    }
}

fn box_element(
    size: f32,
    background: Rgba,
    glyph_color: Rgba,
    state: CheckboxState,
) -> impl IntoElement {
    let radius = size * 0.28125;
    let mut element = div()
        .w(px(size))
        .h(px(size))
        .rounded(px(radius))
        .bg(background)
        .flex()
        .items_center()
        .justify_center();

    element = match state {
        CheckboxState::Off => element,
        CheckboxState::On => element.child(check_mark(glyph_color, size)),
        CheckboxState::Mixed => element.child(
            div()
                .w(px(size * 0.40625))
                .h(px(size * 0.125))
                .rounded(px(size * 0.0625))
                .bg(glyph_color),
        ),
    };

    element
}

fn check_mark(color: Rgba, size: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| draw_check(bounds, color, size, window),
    )
    .size(px(size))
}

fn draw_check(bounds: Bounds<Pixels>, color: Rgba, size: f32, window: &mut Window) {
    let scale = size / 16.0;
    let origin_x = bounds.origin.x + px(3.347 * scale);
    let origin_y = bounds.origin.y + px(3.5375 * scale);
    let width = 9.306 * scale;
    let height = 8.925 * scale;
    let points: [(f32, f32); 12] = [
        (0.3936, 1.0),
        (0.4843, 0.9516),
        (0.9782, 0.1643),
        (1.0, 0.0967),
        (0.9038, 0.0),
        (0.8199, 0.0519),
        (0.3915, 0.7589),
        (0.1726, 0.4737),
        (0.0962, 0.4346),
        (0.0, 0.5327),
        (0.0280, 0.6046),
        (0.3049, 0.9559),
    ];

    let mut builder = PathBuilder::fill();
    for (index, (x, y)) in points.iter().enumerate() {
        let target = point(origin_x + px(x * width), origin_y + px(y * height));
        if index == 0 {
            builder.move_to(target);
        } else {
            builder.line_to(target);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}
