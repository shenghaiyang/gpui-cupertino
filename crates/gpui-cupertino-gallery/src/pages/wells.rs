use gpui::{Div, ParentElement, SharedString, Styled, div, px, rgb};
use gpui_cupertino::{ColorWell, ControlSize, CupertinoTheme, ImageWell};

use crate::ui::{group, size_label};

pub fn page(theme: &CupertinoTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Color Wells",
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
                            ColorWell::new(rgb(0x34C759))
                                .id(SharedString::from(format!("color-well-{}", size.name())))
                                .size(size),
                        )
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(90.0))
                                .text_color(theme.colors.secondary_label)
                                .child("States"),
                        )
                        .child(
                            ColorWell::new(rgb(0x0088FF))
                                .id("color-well-blue")
                                .selected(true),
                        )
                        .child(
                            ColorWell::new(rgb(0xFF383C))
                                .id("color-well-red")
                                .disabled(true),
                        ),
                ),
        ))
        .child(group(
            theme,
            "Image Wells",
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    ImageWell::new().child(
                        div()
                            .size_full()
                            .bg(theme.colors.system_accent())
                            .rounded(px(1.0)),
                    ),
                )
                .child(ImageWell::new().disabled(true)),
        ))
}
