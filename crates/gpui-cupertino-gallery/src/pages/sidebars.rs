use gpui::{Div, IntoElement, ParentElement, Pixels, Styled, div, px};
use gpui_cupertino::{
    AccentColor, CupertinoText, CupertinoTheme, Sidebar, SidebarItem, SidebarSection,
    SidebarSectionHeader, SidebarSize,
};

use crate::ui::{group, tile};

fn icon_size(size: SidebarSize) -> Pixels {
    match size {
        SidebarSize::Small => px(14.0),
        SidebarSize::Medium => px(18.0),
        SidebarSize::Large => px(20.0),
    }
}

fn sample(theme: &CupertinoTheme, size: SidebarSize) -> impl IntoElement {
    let header = |title: &'static str| SidebarSectionHeader::new(title).size(size);
    let icon = |accent: AccentColor| tile(theme.colors.accent_color(accent), icon_size(size));

    div().w(px(200.0)).h(px(240.0)).flex().child(
        Sidebar::new()
            .child(
                div()
                    .flex_none()
                    .px(px(6.0))
                    .pt(px(12.0))
                    .pb(px(8.0))
                    .child(
                        div()
                            .text_style(theme.typography.footnote.emphasized)
                            .text_color(theme.colors.secondary_label)
                            .child(size.name()),
                    ),
            )
            .child(
                SidebarSection::new(header("Library"))
                    .child(
                        SidebarItem::new("Recents")
                            .size(size)
                            .selected(true)
                            .leading(icon(AccentColor::Blue)),
                    )
                    .child(
                        SidebarItem::new("Projects")
                            .size(size)
                            .expanded(true)
                            .leading(icon(AccentColor::Orange))
                            .trailing("12"),
                    )
                    .child(
                        SidebarItem::new("Drafts")
                            .size(size)
                            .level(1)
                            .leading(icon(AccentColor::Teal)),
                    )
                    .child(
                        SidebarItem::new("Archive")
                            .size(size)
                            .level(1)
                            .disabled(true)
                            .leading(icon(AccentColor::Gray)),
                    ),
            )
            .child(
                SidebarSection::new(header("Tags")).child(
                    SidebarItem::new("Design")
                        .size(size)
                        .leading(icon(AccentColor::Purple))
                        .trailing("3"),
                ),
            ),
    )
}

pub fn page(theme: &CupertinoTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Sizes",
            div()
                .flex()
                .items_start()
                .gap_6()
                .child(sample(theme, SidebarSize::Small))
                .child(sample(theme, SidebarSize::Medium))
                .child(sample(theme, SidebarSize::Large)),
        ))
        .child(group(
            theme,
            "Rows",
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(SidebarItem::new("Idle").size(SidebarSize::Medium))
                .child(
                    SidebarItem::new("Selected")
                        .size(SidebarSize::Medium)
                        .selected(true),
                )
                .child(
                    SidebarItem::new("Disabled")
                        .size(SidebarSize::Medium)
                        .disabled(true),
                )
                .child(
                    SidebarItem::new("Expanded")
                        .size(SidebarSize::Medium)
                        .expanded(true)
                        .trailing("Detail"),
                )
                .child(
                    SidebarItem::new("Collapsed")
                        .size(SidebarSize::Medium)
                        .expanded(false),
                )
                .child(
                    SidebarItem::new("Level 1")
                        .size(SidebarSize::Medium)
                        .level(1),
                )
                .child(
                    SidebarItem::new("Level 2")
                        .size(SidebarSize::Medium)
                        .level(2),
                ),
        ))
}
