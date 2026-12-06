use gpui::{IntoElement, ParentElement, Pixels, Rgba, Styled, div, px};
use gpui_cupertino::{ControlSize, CupertinoText, CupertinoTheme};

pub fn tile(color: Rgba, size: Pixels) -> impl IntoElement {
    div().size(size).flex_none().rounded(size / 4.0).bg(color)
}

pub fn group(
    theme: &CupertinoTheme,
    title: &'static str,
    content: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(section_caption(theme, title))
        .child(
            div()
                .p(px(16.0))
                .rounded(px(10.0))
                .bg(theme.materials.ultra_thin)
                .border_1()
                .border_color(theme.colors.secondary_fill)
                .child(content),
        )
}

pub fn control_row(
    theme: &CupertinoTheme,
    label: &'static str,
    control: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .w(px(140.0))
                .text_color(theme.colors.secondary_label)
                .child(label),
        )
        .child(control)
}

pub fn slider_row(
    theme: &CupertinoTheme,
    label: &'static str,
    slider: impl IntoElement,
    value: f32,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .w(px(140.0))
                .text_color(theme.colors.secondary_label)
                .child(label),
        )
        .child(div().w(px(280.0)).child(slider))
        .child(
            div()
                .w(px(52.0))
                .text_color(theme.colors.secondary_label)
                .child(format!("{:.0}%", value * 100.0)),
        )
}

pub fn size_label(size: ControlSize) -> &'static str {
    match size {
        ControlSize::Mini => "Mini",
        ControlSize::Small => "Small",
        ControlSize::Medium => "Regular",
        ControlSize::Large => "Large",
        ControlSize::ExtraLarge => "Extra Large",
    }
}

pub fn section_title(theme: &CupertinoTheme, title: &'static str) -> impl IntoElement {
    div()
        .text_style(theme.typography.title2.emphasized)
        .child(title)
}

pub fn section_caption(theme: &CupertinoTheme, title: &'static str) -> impl IntoElement {
    div()
        .text_style(theme.typography.footnote.emphasized)
        .text_color(theme.colors.secondary_label)
        .child(title)
}
