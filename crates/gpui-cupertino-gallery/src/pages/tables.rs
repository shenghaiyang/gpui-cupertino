use gpui::{Div, ParentElement, Styled, div};
use gpui_cupertino::{ColumnHeader, CupertinoTheme, List, ListRow, SortOrder};

use crate::ui::group;

pub fn page(theme: &CupertinoTheme) -> Div {
    let rows = List::new()
        .child(ListRow::new("Item 1").id("table-row-1"))
        .child(ListRow::new("Item 2").id("table-row-2").alternating(true))
        .child(ListRow::new("Item 3").id("table-row-3"))
        .child(ListRow::new("Item 4").id("table-row-4").alternating(true));

    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(group(
            theme,
            "Table",
            div()
                .w_full()
                .child(
                    ColumnHeader::new("Name")
                        .first(true)
                        .sort(Some(SortOrder::Ascending)),
                )
                .child(rows),
        ))
        .child(group(
            theme,
            "Sort States",
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(
                    ColumnHeader::new("Ascending")
                        .first(true)
                        .sort(Some(SortOrder::Ascending)),
                )
                .child(
                    ColumnHeader::new("Descending")
                        .first(true)
                        .sort(Some(SortOrder::Descending)),
                )
                .child(ColumnHeader::new("Unsorted").first(true)),
        ))
}
