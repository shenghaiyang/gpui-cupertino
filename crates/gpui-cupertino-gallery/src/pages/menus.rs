use gpui::{Div, ParentElement, SharedString, Styled, div};
use gpui_cupertino::{CupertinoTheme, Menu, MenuItem, MenuSize};

use crate::ui::group;
use crate::ui::section_caption;

pub fn page(theme: &CupertinoTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Menu Sizes",
            div()
                .flex()
                .items_start()
                .gap_6()
                .children(MenuSize::ALL.map(|size| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(section_caption(theme, size.name()))
                        .child(demo_menu(size, false))
                })),
        ))
        .child(group(
            theme,
            "Selection",
            div()
                .flex()
                .items_start()
                .gap_6()
                .children(MenuSize::ALL.map(|size| demo_menu(size, true))),
        ))
}

fn demo_menu(size: MenuSize, selection: bool) -> Menu {
    let items = if selection {
        vec![
            MenuItem::header("Selection"),
            MenuItem::new("Automatic").checked(true),
            MenuItem::new("Always"),
            MenuItem::new("Never").separator_before(true),
            MenuItem::new("Disabled").disabled(true),
        ]
    } else {
        vec![
            MenuItem::header("Section"),
            MenuItem::new("New File").shortcut("⌘N"),
            MenuItem::new("Open…").shortcut("⌘O"),
            MenuItem::new("Recent").submenu(true),
            MenuItem::new("Save").shortcut("⌘S"),
            MenuItem::new("Disabled").disabled(true),
            MenuItem::new("Delete").separator_before(true),
        ]
    };
    Menu::new(items)
        .id(SharedString::from(format!(
            "gallery-menu-{}-{selection}",
            size.name()
        )))
        .size(size)
        .selection(selection)
}
