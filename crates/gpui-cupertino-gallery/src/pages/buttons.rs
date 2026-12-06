use gpui::{Div, ParentElement, SharedString, Styled, div, px};
use gpui_cupertino::{Button, ButtonStyle, ControlSize, CupertinoTheme, ToggleButton};

use crate::ui::{group, size_label};

pub fn page(theme: &CupertinoTheme) -> Div {
    let styles = [
        ButtonStyle::Borderless,
        ButtonStyle::Bordered,
        ButtonStyle::Tinted,
        ButtonStyle::Prominent,
        ButtonStyle::Destructive,
        ButtonStyle::ProminentDestructive,
    ];

    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Styles",
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(styles.into_iter().map(|style| {
                    Button::new("Button")
                        .id(SharedString::from(format!("button-{style:?}")))
                        .style(style)
                })),
        ))
        .child(group(
            theme,
            "Sizes",
            div()
                .flex()
                .flex_col()
                .gap_3()
                .children(ControlSize::ALL.map(|size| {
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(90.0))
                                .text_color(theme.colors.secondary_label)
                                .child(size_label(size)),
                        )
                        .child(
                            Button::new("Button")
                                .id(SharedString::from(format!("size-bordered-{}", size.name())))
                                .size(size),
                        )
                        .child(
                            Button::new("Button")
                                .id(SharedString::from(format!(
                                    "size-prominent-{}",
                                    size.name()
                                )))
                                .size(size)
                                .style(ButtonStyle::Prominent),
                        )
                        .child(
                            ToggleButton::new("Toggle", true)
                                .id(SharedString::from(format!("size-toggle-{}", size.name())))
                                .size(size),
                        )
                })),
        ))
        .child(group(
            theme,
            "Disabled",
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(styles.into_iter().map(|style| {
                    Button::new("Disabled")
                        .id(SharedString::from(format!("disabled-{style:?}")))
                        .style(style)
                        .disabled(true)
                })),
        ))
        .child(group(
            theme,
            "Toggle Buttons",
            div()
                .flex()
                .gap_2()
                .child(ToggleButton::new("Off", false).id("toggle-off"))
                .child(ToggleButton::new("On", true).id("toggle-on"))
                .child(
                    ToggleButton::new("Disabled", false)
                        .id("toggle-disabled")
                        .disabled(true),
                ),
        ))
}
