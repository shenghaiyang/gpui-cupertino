use gpui::{Div, ParentElement, Styled, div, px};
use gpui_cupertino::{
    AccentColor, Alert, AlertButton, AlertButtonStyle, AlertLayout, CupertinoTheme, Glyph,
    Notification, Popover, Sheet, Sidebar, SidebarItem, SidebarSection, SidebarSectionHeader,
    SidebarSize, Titlebar, Toolbar, ToolbarButton, ToolbarButtonGroup, ToolbarSeparator,
    ToolbarSize, WindowControls, WindowFrame,
};

use crate::ui::{group, tile};

pub fn page(theme: &CupertinoTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Window",
            WindowFrame::new(
                div()
                    .w(px(680.0))
                    .h(px(320.0))
                    .flex()
                    .flex_col()
                    .child(Titlebar::new("Window").leading(WindowControls::new(true)))
                    .child(
                        Toolbar::new()
                            .leading(ToolbarButton::new(Glyph::Plus))
                            .center(
                                ToolbarButtonGroup::new(ToolbarSize::Medium)
                                    .child(ToolbarButton::new(Glyph::ChevronLeft))
                                    .child(ToolbarButton::new(Glyph::ChevronRight)),
                            )
                            .trailing(ToolbarSeparator::new(ToolbarSize::Medium))
                            .trailing(ToolbarButton::new(Glyph::Search)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .child(
                                Sidebar::new().width(px(200.0)).child(
                                    SidebarSection::new(
                                        SidebarSectionHeader::new("Favorites")
                                            .size(SidebarSize::Medium),
                                    )
                                    .child(
                                        SidebarItem::new("Documents")
                                            .id("preview-documents")
                                            .size(SidebarSize::Medium)
                                            .leading(tile(
                                                theme.colors.accent_color(AccentColor::Blue),
                                                px(18.0),
                                            ))
                                            .selected(true),
                                    )
                                    .child(
                                        SidebarItem::new("Downloads")
                                            .id("preview-downloads")
                                            .size(SidebarSize::Medium)
                                            .level(1)
                                            .leading(tile(
                                                theme.colors.accent_color(AccentColor::Teal),
                                                px(18.0),
                                            )),
                                    ),
                                ),
                            )
                            .child(div().flex_1().p_4().child("Content")),
                    ),
            ),
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap_4()
                .child(Popover::new(div().p_4().child("Popover content")))
                .child(Sheet::new(
                    div().p(px(16.0)).w(px(240.0)).h(px(160.0)).child("Sheet"),
                ))
                .child(
                    Alert::new("Alert", "Message")
                        .button(AlertButton::new("OK", AlertButtonStyle::Primary))
                        .button(AlertButton::new("Cancel", AlertButtonStyle::Secondary))
                        .layout(AlertLayout::SideBySide),
                )
                .child(
                    Notification::new("Notification", "Message")
                        .action(AlertButton::new("Show", AlertButtonStyle::Primary)),
                ),
        )
}
