use gpui::{Context, Div, ParentElement, Styled, div};
use gpui_cupertino::{Checkbox, CheckboxState, ControlSize, CupertinoTheme};

use crate::Gallery;
use crate::ui::{control_row, group};

impl Gallery {
    pub fn checkboxes_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();

        let checkbox = {
            let entity = entity.clone();
            Checkbox::new(if self.checkbox_a {
                CheckboxState::On
            } else {
                CheckboxState::Off
            })
            .id("checkbox-a")
            .label("Interactive")
            .on_change(move |state, _, cx| {
                entity.update(cx, |this, cx| {
                    this.checkbox_a = state == CheckboxState::On;
                    cx.notify();
                });
            })
        };
        let checkbox_checked = Checkbox::new(CheckboxState::On)
            .id("checkbox-checked")
            .label("Checked");
        let checkbox_mixed = Checkbox::new(CheckboxState::Mixed)
            .id("checkbox-mixed")
            .label("Mixed");
        let checkbox_disabled = Checkbox::new(CheckboxState::On)
            .id("checkbox-disabled")
            .label("Disabled")
            .disabled(true);

        let sizes = div()
            .flex()
            .flex_col()
            .gap_3()
            .children(ControlSize::ALL.into_iter().map(|size| {
                control_row(
                    theme,
                    size.name(),
                    div()
                        .flex()
                        .items_center()
                        .gap_6()
                        .child(
                            Checkbox::new(CheckboxState::Off)
                                .id(format!("checkbox-{}-off", size.name()))
                                .size(size),
                        )
                        .child(
                            Checkbox::new(CheckboxState::On)
                                .id(format!("checkbox-{}-on", size.name()))
                                .size(size),
                        )
                        .child(
                            Checkbox::new(CheckboxState::Mixed)
                                .id(format!("checkbox-{}-mixed", size.name()))
                                .size(size),
                        ),
                )
            }));

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Checkboxes",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(control_row(theme, "Interactive", checkbox))
                    .child(control_row(theme, "Checked", checkbox_checked))
                    .child(control_row(theme, "Mixed", checkbox_mixed))
                    .child(control_row(theme, "Disabled", checkbox_disabled)),
            ))
            .child(group(theme, "Sizes", sizes))
    }
}
