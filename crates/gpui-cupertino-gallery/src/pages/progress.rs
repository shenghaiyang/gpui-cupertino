use gpui::{Context, Div, ParentElement, Styled, div};
use gpui_cupertino::{
    CircularLoadingIndicator, CircularProgressIndicator, CupertinoTheme, LinearLoadingIndicator,
    LinearProgressIndicator, ProgressSize, Slider,
};

use crate::Gallery;
use crate::ui::{group, slider_row};

impl Gallery {
    pub fn progress_page(&self, theme: &CupertinoTheme, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity();
        let slider = {
            let entity = entity.clone();
            Slider::new(self.progress_value)
                .id("progress-value")
                .on_change(move |value, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.progress_value = value;
                        cx.notify();
                    });
                })
        };
        let value = self.progress_value;

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Determinate",
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(slider_row(theme, "Value", slider, value))
                    .child(
                        LinearProgressIndicator::new(value)
                            .id("linear-progress-indicator")
                            .size(ProgressSize::Medium),
                    )
                    .child(
                        LinearProgressIndicator::new(value)
                            .id("linear-progress-indicator-small")
                            .size(ProgressSize::Small),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_6()
                            .child(
                                CircularProgressIndicator::new(value)
                                    .id("circular-progress-indicator"),
                            )
                            .child(
                                CircularProgressIndicator::new(value)
                                    .id("circular-progress-indicator-small")
                                    .size(ProgressSize::Small),
                            ),
                    ),
            ))
            .child(group(
                theme,
                "Indeterminate",
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(LinearLoadingIndicator::new().id("linear-loading-indicator"))
                    .child(
                        LinearLoadingIndicator::new()
                            .id("linear-loading-indicator-small")
                            .size(ProgressSize::Small),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_6()
                            .child(CircularLoadingIndicator::new().id("circular-loading-indicator"))
                            .child(
                                CircularLoadingIndicator::new()
                                    .id("circular-loading-indicator-small")
                                    .size(ProgressSize::Small),
                            ),
                    ),
            ))
    }
}
