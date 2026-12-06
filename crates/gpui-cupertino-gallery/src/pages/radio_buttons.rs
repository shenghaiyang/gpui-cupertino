use gpui::{Context, Div, ParentElement, SharedString, Styled, div};
use gpui_cupertino::{ControlSize, CupertinoTheme, RadioButton, RadioState};

use crate::Gallery;
use crate::ui::{control_row, group};

impl Gallery {
    pub fn radio_buttons_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();

        let radios = div()
            .flex()
            .items_center()
            .gap_4()
            .children((0..3).map(|index| {
                let entity = entity.clone();
                RadioButton::new(self.radio == index)
                    .id(SharedString::from(format!("radio-{index}")))
                    .label(["Small", "Medium", "Large"][index])
                    .on_change(move |_, cx| {
                        entity.update(cx, |this, cx| {
                            this.radio = index;
                            cx.notify();
                        });
                    })
            }));
        let radio_disabled = div()
            .flex()
            .items_center()
            .gap_4()
            .child(
                RadioButton::new(false)
                    .id("radio-disabled-off")
                    .label("Unselected")
                    .disabled(true),
            )
            .child(
                RadioButton::new(true)
                    .id("radio-disabled-on")
                    .label("Selected")
                    .disabled(true),
            );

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
                            RadioButton::new(false)
                                .id(format!("radio-{}-off", size.name()))
                                .size(size),
                        )
                        .child(
                            RadioButton::new(true)
                                .id(format!("radio-{}-on", size.name()))
                                .size(size),
                        )
                        .child(
                            RadioButton::new(true)
                                .id(format!("radio-{}-mixed", size.name()))
                                .state(RadioState::Mixed)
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
                "Radio Group",
                control_row(theme, "Size", radios),
            ))
            .child(group(
                theme,
                "Disabled",
                control_row(theme, "State", radio_disabled),
            ))
            .child(group(theme, "Sizes", sizes))
    }
}
