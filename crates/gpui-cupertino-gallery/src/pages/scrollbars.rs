use std::time::Duration;

use gpui::{
    App, AsyncApp, Context, Div, Entity, InteractiveElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, WeakEntity, Window, div, px,
};
use gpui_cupertino::{CupertinoText, CupertinoTheme, List, ListRow, Scrollbar};

use crate::Gallery;
use crate::ui::group;

impl Gallery {
    pub fn scrollbars_page(
        &self,
        theme: &CupertinoTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let entity = cx.entity();

        if f32::from(self.list_scroll.bounds().size.height) == 0.0 {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }

        let (list_position, list_visible) = scroll_metrics(&self.list_scroll, true);
        let (strip_position, strip_visible) = scroll_metrics(&self.strip_scroll, false);

        let mut rows = List::new();
        for index in 0..40 {
            rows = rows.child(
                ListRow::new(format!("Row {}", index + 1))
                    .id(format!("scroll-row-{index}"))
                    .alternating(index % 2 == 1),
            );
        }

        let list = div()
            .id("scrollbar-list")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .on_scroll({
                let entity = entity.clone();
                move |_, _, cx| notify_scroll(&entity, cx)
            })
            .child(rows);

        let strip = div()
            .id("scrollbar-strip")
            .size_full()
            .flex()
            .items_center()
            .gap_3()
            .overflow_x_scroll()
            .track_scroll(&self.strip_scroll)
            .on_scroll({
                let entity = entity.clone();
                move |_, _, cx| notify_scroll(&entity, cx)
            })
            .children((0..24).map(|index| {
                div()
                    .w(px(96.0))
                    .h(px(64.0))
                    .flex_none()
                    .rounded(px(8.0))
                    .bg(theme.colors.secondary_fill)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(format!("Tile {}", index + 1))
            }));

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(group(
                theme,
                "Scrollable List",
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .w(px(320.0))
                            .h(px(240.0))
                            .relative()
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme.colors.secondary_fill)
                            .child(list)
                            .child(
                                div().absolute().top_0().right_0().child(
                                    Scrollbar::vertical(list_position, list_visible, px(238.0))
                                        .active(self.scroll_active),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .text_style(theme.typography.caption1.regular)
                            .text_color(theme.colors.secondary_label)
                            .child("Scroll with the wheel or trackpad to move the thumb."),
                    ),
            ))
            .child(group(
                theme,
                "Scrollable Strip",
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .w(px(480.0))
                            .h(px(76.0))
                            .relative()
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(theme.colors.secondary_fill)
                            .child(strip)
                            .child(
                                div().absolute().bottom_0().left_0().child(
                                    Scrollbar::horizontal(strip_position, strip_visible, px(478.0))
                                        .active(self.scroll_active),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .text_style(theme.typography.caption1.regular)
                            .text_color(theme.colors.secondary_label)
                            .child("Horizontal overflow drives the bottom scrollbar."),
                    ),
            ))
            .child(group(
                theme,
                "Static",
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .child(Scrollbar::vertical(0.2, 0.4, px(120.0)))
                    .child(Scrollbar::horizontal(0.5, 0.3, px(200.0)).active(true)),
            ))
    }
}

fn scroll_metrics(handle: &ScrollHandle, vertical: bool) -> (f32, f32) {
    let bounds = handle.bounds();
    let viewport = f32::from(if vertical {
        bounds.size.height
    } else {
        bounds.size.width
    });
    let offset = f32::from(if vertical {
        handle.offset().y
    } else {
        handle.offset().x
    });
    let max = f32::from(if vertical {
        handle.max_offset().y
    } else {
        handle.max_offset().x
    });

    if viewport <= 0.0 || max <= 0.0 {
        return (0.0, 1.0);
    }

    (
        (-offset / max).clamp(0.0, 1.0),
        (viewport / (viewport + max)).clamp(0.0, 1.0),
    )
}

fn notify_scroll(entity: &Entity<Gallery>, cx: &mut App) {
    entity.update(cx, |this, cx| {
        this.scroll_tick += 1;
        let tick = this.scroll_tick;
        this.scroll_active = true;
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Gallery>, cx: &mut AsyncApp| {
            cx.background_executor()
                .timer(Duration::from_millis(700))
                .await;
            this.update(cx, |this, cx| {
                if this.scroll_tick == tick {
                    this.scroll_active = false;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    });
}
