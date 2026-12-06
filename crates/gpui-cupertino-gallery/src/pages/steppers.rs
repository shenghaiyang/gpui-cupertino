use gpui::{Context, Div, ParentElement, SharedString, Styled, div, px};
use gpui_cupertino::{ControlSize, CupertinoTheme, Stepper};

use crate::Gallery;
use crate::ui::{control_row, group, size_label};

impl Gallery {
    pub fn steppers_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();
        let value = div()
            .w(px(28.0))
            .text_color(theme.colors.secondary_label)
            .child(format!("{}", self.stepper));

        let stepper = {
            let entity = entity.clone();
            Stepper::new()
                .id("stepper-value")
                .on_step(move |delta, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.stepper = (this.stepper + delta).clamp(0, 10);
                        cx.notify();
                    });
                })
        };
        let disabled = Stepper::new().id("stepper-disabled").disabled(true);

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Steppers",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(control_row(
                        theme,
                        "Value",
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(value)
                            .child(stepper),
                    ))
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
                        let stepper = Stepper::new()
                            .id(SharedString::from(format!("stepper-size-{}", size.name())))
                            .size(size)
                            .on_step(move |delta, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.stepper = (this.stepper + delta).clamp(0, 10);
                                    cx.notify();
                                });
                            });
                        control_row(
                            theme,
                            size_label(size),
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .w(px(28.0))
                                        .text_color(theme.colors.secondary_label)
                                        .child(format!("{}", self.stepper)),
                                )
                                .child(stepper),
                        )
                    })),
            ))
    }
}
