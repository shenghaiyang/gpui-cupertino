use gpui::{Div, ParentElement, Styled, div, px};
use gpui_cupertino::{ControlSize, CupertinoTheme};

use crate::Gallery;
use crate::ui::{group, size_label};

impl Gallery {
    pub fn text_fields_page(&self, theme: &CupertinoTheme) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Sizes",
                div().flex().flex_col().gap_3().children(
                    self.field_sizes
                        .iter()
                        .zip(self.search_sizes.iter())
                        .zip(ControlSize::ALL)
                        .map(|((field, search), size)| {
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
                                .child(div().w(px(200.0)).child(field.clone()))
                                .child(div().w(px(200.0)).child(search.clone()))
                        }),
                ),
            ))
            .child(group(
                theme,
                "States",
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(div().w(px(200.0)).child(self.plain_field.clone()))
                    .child(div().w(px(200.0)).child(self.filled_field.clone()))
                    .child(div().w(px(200.0)).child(self.disabled_field.clone())),
            ))
            .child(group(
                theme,
                "Search Fields",
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(div().w(px(200.0)).child(self.search_field.clone()))
                    .child(div().w(px(200.0)).child(self.search_value_field.clone()))
                    .child(div().w(px(200.0)).child(self.disabled_search_field.clone())),
            ))
    }
}
