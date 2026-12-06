use gpui::{Context, Div, ParentElement, Styled, div};
use gpui_cupertino::{ControlSize, CupertinoTheme, Switch};

use crate::Gallery;
use crate::ui::{control_row, group};

impl Gallery {
    pub fn switches_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();

        let switch_a = {
            let entity = entity.clone();
            Switch::new(self.switch_a)
                .id("switch-a")
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.switch_a = value;
                        cx.notify();
                    });
                })
        };
        let switch_b = {
            let entity = entity.clone();
            Switch::new(self.switch_b)
                .id("switch-b")
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.switch_b = value;
                        cx.notify();
                    });
                })
        };
        let switch_disabled = Switch::new(true).id("switch-disabled").disabled(true);

        let sizes =
            div()
                .flex()
                .flex_col()
                .gap_3()
                .children(ControlSize::ALL.into_iter().flat_map(|size| {
                    [control_row(
                        theme,
                        size.name(),
                        div()
                            .flex()
                            .items_center()
                            .gap_6()
                            .child(
                                Switch::new(false)
                                    .id(format!("switch-{}-off", size.name()))
                                    .size(size),
                            )
                            .child(
                                Switch::new(true)
                                    .id(format!("switch-{}-on", size.name()))
                                    .size(size),
                            ),
                    )]
                }));

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Interactive",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(control_row(theme, "Off", switch_a))
                    .child(control_row(theme, "On", switch_b))
                    .child(control_row(theme, "Disabled", switch_disabled)),
            ))
            .child(group(theme, "Sizes", sizes))
    }
}
