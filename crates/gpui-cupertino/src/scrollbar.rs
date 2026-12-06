use crate::theme;
use crate::util::overlay;
use gpui::{App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div, px};

#[derive(IntoElement)]
pub struct Scrollbar {
    vertical: bool,
    position: f32,
    visible: f32,
    track_length: Pixels,
    active: bool,
}

impl Scrollbar {
    pub fn vertical(position: f32, visible: f32, track_length: Pixels) -> Self {
        Self {
            vertical: true,
            position: position.clamp(0.0, 1.0),
            visible: visible.clamp(0.0, 1.0),
            track_length,
            active: false,
        }
    }

    pub fn horizontal(position: f32, visible: f32, track_length: Pixels) -> Self {
        Self {
            vertical: false,
            position: position.clamp(0.0, 1.0),
            visible: visible.clamp(0.0, 1.0),
            track_length,
            active: false,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let color = overlay(&theme, if self.active { 0.5 } else { 0.35 });
        let track = f32::from(self.track_length);
        let thumb = (self.visible * track).max(24.0).min(track);
        let offset = self.position * (track - thumb);

        if self.vertical {
            div().w(px(12.0)).h(self.track_length).relative().child(
                div()
                    .absolute()
                    .left(px(3.0))
                    .top(px(offset))
                    .w(px(6.0))
                    .h(px(thumb))
                    .rounded(px(3.0))
                    .bg(color),
            )
        } else {
            div().h(px(12.0)).w(self.track_length).relative().child(
                div()
                    .absolute()
                    .top(px(3.0))
                    .left(px(offset))
                    .h(px(6.0))
                    .w(px(thumb))
                    .rounded(px(3.0))
                    .bg(color),
            )
        }
    }
}
