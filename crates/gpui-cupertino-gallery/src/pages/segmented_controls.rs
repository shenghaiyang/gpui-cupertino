use gpui::{Context, Div, ParentElement, SharedString, Styled, div};
use gpui_cupertino::{ControlSize, CupertinoTheme, SegmentedControl};

use crate::Gallery;
use crate::ui::{control_row, group, size_label};

impl Gallery {
    pub fn segmented_controls_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();

        let trio = {
            let entity = entity.clone();
            SegmentedControl::new(["Day", "Week", "Month"])
                .id("segmented-trio")
                .selected(Some(self.segment))
                .on_change(move |index, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.segment = index;
                        cx.notify();
                    });
                })
        };
        let duo = {
            let entity = entity.clone();
            SegmentedControl::new(["On", "Off"])
                .id("segmented-duo")
                .selected(Some(self.segment_duo))
                .on_change(move |index, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.segment_duo = index;
                        cx.notify();
                    });
                })
        };
        let disabled = SegmentedControl::new(["Day", "Week", "Month"])
            .id("segmented-disabled")
            .selected(Some(1))
            .disabled(true);

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Segmented Controls",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(control_row(theme, "Three segments", trio))
                    .child(control_row(theme, "Two segments", duo))
                    .child(control_row(theme, "Disabled", disabled)),
            ))
            .child(group(
                theme,
                "Sizes",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(ControlSize::ALL.into_iter().map(|size| {
                        let entity = entity.clone();
                        let control = SegmentedControl::new(["Day", "Week", "Month"])
                            .id(SharedString::from(format!(
                                "segmented-size-{}",
                                size.name()
                            )))
                            .size(size)
                            .selected(Some(self.segment))
                            .on_change(move |index, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.segment = index;
                                    cx.notify();
                                });
                            });
                        control_row(theme, size_label(size), control)
                    })),
            ))
    }
}
