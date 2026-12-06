use gpui::{Context, Div, ParentElement, SharedString, Styled, div};
use gpui_cupertino::{ControlSize, CupertinoTheme, Slider};

use crate::Gallery;
use crate::ui::{group, size_label, slider_row};

impl Gallery {
    pub fn sliders_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();

        let slider = {
            let entity = entity.clone();
            Slider::new(self.slider)
                .id("slider-volume")
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.slider = value;
                        cx.notify();
                    });
                })
        };
        let slider_ticks = {
            let entity = entity.clone();
            Slider::new(self.slider_ticks)
                .id("slider-ticks")
                .ticks(true)
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.slider_ticks = value;
                        cx.notify();
                    });
                })
        };
        let slider_center = {
            let entity = entity.clone();
            Slider::new(self.slider_center)
                .id("slider-center")
                .center_biased(true)
                .ticks(true)
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.slider_center = value;
                        cx.notify();
                    });
                })
        };
        let slider_disabled = Slider::new(0.5).id("slider-disabled").disabled(true);
        let slider_value = self.slider;

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Sliders",
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(slider_row(theme, "Volume", slider, slider_value))
                    .child(slider_row(
                        theme,
                        "With ticks",
                        slider_ticks,
                        self.slider_ticks,
                    ))
                    .child(slider_row(
                        theme,
                        "Center biased",
                        slider_center,
                        self.slider_center,
                    ))
                    .child(slider_row(theme, "Disabled", slider_disabled, 0.5)),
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
                        let slider = Slider::new(slider_value)
                            .id(SharedString::from(format!("slider-size-{}", size.name())))
                            .size(size)
                            .on_change(move |value, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.slider = value;
                                    cx.notify();
                                });
                            });
                        slider_row(theme, size_label(size), slider, slider_value)
                    })),
            ))
    }
}
