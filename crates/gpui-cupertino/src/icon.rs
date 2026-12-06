use gpui::{IntoElement, Pixels, Rgba, Styled, svg};

pub fn icon(data: &'static [u8], color: impl Into<Rgba>, size: Pixels) -> impl IntoElement {
    svg().data(data).size(size).text_color(color.into())
}
