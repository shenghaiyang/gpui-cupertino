use gpui::{Div, ParentElement, Styled, div, px};
use gpui_cupertino::{CupertinoText, CupertinoTheme};

use crate::ui::section_title;

pub fn page(theme: &CupertinoTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(section_title(theme, "Typography"))
        .children(theme.typography.all().into_iter().map(|(name, pair)| {
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .w(px(110.0))
                        .text_color(theme.colors.secondary_label)
                        .child(name),
                )
                .child(div().text_style(pair.regular).child("The quick brown fox"))
                .child(
                    div()
                        .text_style(pair.emphasized)
                        .child("The quick brown fox"),
                )
        }))
}
