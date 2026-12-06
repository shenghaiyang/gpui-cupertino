use gpui::{Div, IntoElement, ParentElement, Rgba, Styled, div, px};
use gpui_cupertino::{AccentColor, CupertinoTheme};

use crate::ui::section_caption;

pub fn page(theme: &CupertinoTheme) -> Div {
    let colors = &theme.colors;
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(swatch_group(
            theme,
            "Text",
            vec![
                ("Label", colors.label),
                ("Secondary", colors.secondary_label),
                ("Tertiary", colors.tertiary_label),
                ("Quaternary", colors.quaternary_label),
                ("Quinary", colors.quinary_label),
                ("Seximal", colors.seximal_label),
            ],
        ))
        .child(swatch_group(
            theme,
            "Fills",
            vec![
                ("Primary", colors.primary_fill),
                ("Secondary", colors.secondary_fill),
                ("Tertiary", colors.tertiary_fill),
                ("Quaternary", colors.quaternary_fill),
                ("Quinary", colors.quinary_fill),
            ],
        ))
        .child(accents_group(theme))
}

fn accents_group(theme: &CupertinoTheme) -> impl IntoElement {
    let colors = &theme.colors;
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(section_caption(theme, "Accents (opaque / vibrant)"))
        .children(AccentColor::ALL.into_iter().map(|accent| {
            let opaque = colors.accent_color(accent);
            let vibrant = colors.vibrant_accent(accent).unwrap_or(opaque);
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .w(px(72.0))
                        .h(px(28.0))
                        .rounded(px(5.0))
                        .border_1()
                        .border_color(colors.tertiary_fill)
                        .bg(opaque),
                )
                .child(
                    div()
                        .w(px(72.0))
                        .h(px(28.0))
                        .rounded(px(5.0))
                        .border_1()
                        .border_color(colors.tertiary_fill)
                        .bg(vibrant),
                )
                .child(div().w(px(130.0)).child(accent.name()))
                .child(
                    div()
                        .text_color(colors.secondary_label)
                        .child(describe(opaque)),
                )
        }))
}

fn swatch_group(
    theme: &CupertinoTheme,
    title: &'static str,
    items: Vec<(&'static str, Rgba)>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(section_caption(theme, title))
        .children(
            items
                .into_iter()
                .map(|(name, color)| swatch(theme, name, color)),
        )
}

fn swatch(theme: &CupertinoTheme, name: &'static str, color: Rgba) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .w(px(72.0))
                .h(px(28.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(theme.colors.tertiary_fill)
                .bg(color),
        )
        .child(div().w(px(130.0)).child(name))
        .child(
            div()
                .text_color(theme.colors.secondary_label)
                .child(describe(color)),
        )
}

fn describe(color: Rgba) -> String {
    format!(
        "#{:02X}{:02X}{:02X} {:.0}%",
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
        color.a * 100.0
    )
}
