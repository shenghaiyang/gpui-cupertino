use gpui::{Div, ParentElement, Styled, div, px};
use gpui_cupertino::{
    ArrowButton, ControlSize, CupertinoTheme, DisclosureButton, Glyph, GroupBox, Tooltip,
};

use crate::Gallery;
use crate::ui::{group, size_label};

impl Gallery {
    pub fn popups_page(&self, theme: &CupertinoTheme) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Disclosure & Arrow Buttons",
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(DisclosureButton::new(false).id("disclosure-closed"))
                    .child(DisclosureButton::new(true).id("disclosure-open"))
                    .child(ArrowButton::new(Glyph::ChevronLeft).id("arrow-left"))
                    .child(ArrowButton::new(Glyph::ChevronRight).id("arrow-right"))
                    .child(Tooltip::new("Tooltip")),
            ))
            .child(group(
                theme,
                "Pop Up Buttons",
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(self.pop_up.clone())
                    .child(self.pulldown.clone()),
            ))
            .child(group(
                theme,
                "Pop Up Sizes",
                div().flex().flex_col().gap_3().children(
                    self.pop_up_sizes
                        .iter()
                        .zip(ControlSize::ALL)
                        .map(|(pop_up, size)| {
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
                                .child(pop_up.clone())
                        }),
                ),
            ))
            .child(group(
                theme,
                "Pulldown Sizes",
                div().flex().flex_col().gap_3().children(
                    self.pulldown_sizes
                        .iter()
                        .zip(ControlSize::ALL)
                        .map(|(pulldown, size)| {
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
                                .child(pulldown.clone())
                        }),
                ),
            ))
            .child(group(
                theme,
                "Context Menu",
                div().w(px(280.0)).child(self.context_menu.clone()),
            ))
            .child(GroupBox::new("Group Box", div().child("Content")))
    }
}
