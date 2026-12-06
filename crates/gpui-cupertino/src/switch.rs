use gpui::{
    App, BoxShadow, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::theme;
use crate::toggle_metrics::ControlSize;
use crate::util::{overlay, shade};

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: Option<SharedString>,
    on: bool,
    disabled: bool,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(on: bool) -> Self {
        Self {
            id: None,
            on,
            disabled: false,
            size: ControlSize::Medium,
            on_change: None,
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

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let (track_width, track_height, knob_width, inset) = self.size.switch_metrics();
        let knob_height = track_height - inset * 2.0;
        let accent = theme.colors.system_accent();
        let dark = theme.appearance.is_dark();

        let track = if self.on {
            accent
        } else {
            overlay(&theme, 0.10)
        };
        let pressed_track = if self.on {
            shade(accent, 0.08)
        } else {
            overlay(&theme, 0.19)
        };
        let disabled_track = if self.on {
            accent
        } else {
            overlay(&theme, if dark { 0.05 } else { 0.10 })
        };

        let knob_left = if self.on {
            px(track_width - knob_width - inset)
        } else {
            px(inset)
        };
        let id = ElementId::Name(self.id.unwrap_or_else(|| SharedString::from("switch")));

        let mut element = div()
            .id(id)
            .w(px(track_width))
            .h(px(track_height))
            .rounded(px(track_height / 2.0))
            .relative()
            .bg(track)
            .active(move |this| this.bg(pressed_track))
            .child(
                div()
                    .absolute()
                    .top(px(inset))
                    .left(knob_left)
                    .w(px(knob_width))
                    .h(px(knob_height))
                    .rounded(px(knob_height / 2.0))
                    .bg(rgb(0xFFFFFF))
                    .shadow(vec![
                        BoxShadow::new(px(0.0), px(3.0), rgba(0x0000000D).into())
                            .blur_radius(px(36.0)),
                    ]),
            );

        if self.disabled {
            element = element.bg(disabled_track).cursor_default();
        } else {
            element = element.cursor_pointer();
            if let Some(handler) = self.on_change {
                let on = !self.on;
                element = element.on_click(move |_, window, cx| handler(on, window, cx));
            }
        }

        element
    }
}
