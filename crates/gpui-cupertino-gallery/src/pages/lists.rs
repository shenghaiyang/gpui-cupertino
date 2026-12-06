use gpui::{Context, Div, ParentElement, Styled, div};
use gpui_cupertino::{CupertinoTheme, List, ListRow};

use crate::Gallery;
use crate::ui::group;

impl Gallery {
    pub fn lists_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();
        let mut rows = List::new();
        for index in 0..5 {
            let entity = entity.clone();
            rows = rows.child(
                ListRow::new(format!("Item {}", index + 1))
                    .id(format!("list-row-{index}"))
                    .selected(self.selected_row == index)
                    .alternating(index % 2 == 1)
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.selected_row = index;
                            cx.notify();
                        });
                    }),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(theme, "Selectable Rows", div().w_full().child(rows)))
            .child(group(
                theme,
                "Alternating Rows",
                List::new()
                    .child(ListRow::new("Row 1").id("plain-row-1"))
                    .child(ListRow::new("Row 2").id("plain-row-2").alternating(true))
                    .child(ListRow::new("Row 3").id("plain-row-3"))
                    .child(ListRow::new("Row 4").id("plain-row-4").alternating(true)),
            ))
    }
}
