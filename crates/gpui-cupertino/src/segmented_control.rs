use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::toggle_metrics::ControlSize;
use crate::util::{overlay, shade, transparent};
use crate::{CupertinoText, CupertinoTheme, TextStyle, theme};

type ChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

const SEGMENT_PADDING: f32 = 6.0;

#[derive(Clone, Copy)]
struct Metrics {
    height: f32,
    min_segment_width: f32,
    radius: f32,
    separator_height: f32,
    label: TextStyle,
}

impl Metrics {
    fn new(size: ControlSize) -> Self {
        let (height, min_segment_width, radius, separator_height, label_size, label_line) =
            match size {
                ControlSize::Mini => (16.0, 23.0, 4.0, 10.0, 10.0, 13.0),
                ControlSize::Small => (20.0, 26.0, 5.0, 12.0, 11.0, 14.0),
                ControlSize::Medium => (24.0, 30.0, 6.0, 14.0, 13.0, 16.0),
                ControlSize::Large => (28.0, 34.0, 14.0, 18.0, 13.0, 16.0),
                ControlSize::ExtraLarge => (36.0, 38.0, 18.0, 20.0, 13.0, 16.0),
            };
        Self {
            height,
            min_segment_width,
            radius,
            separator_height,
            label: TextStyle::new(label_size, label_line, 510.0),
        }
    }
}

struct Palette {
    container: Rgba,
    separator: Rgba,
    selected: Rgba,
    selected_pressed: Rgba,
    unselected_pressed: Rgba,
    label: Rgba,
    selected_label: Rgba,
}

fn palette(theme: &CupertinoTheme, disabled: bool, inactive: bool) -> Palette {
    let dark = theme.appearance.is_dark();
    let glass = theme.appearance.is_vibrant();
    let accent = if glass {
        theme
            .colors
            .vibrant_accent(theme.colors.accent)
            .unwrap_or_else(|| theme.colors.system_accent())
    } else {
        theme.colors.system_accent()
    };

    let container = if glass {
        if dark {
            rgba(0xFFFFFF2B)
        } else {
            rgba(0x0000002E)
        }
    } else {
        overlay(theme, 0.08)
    };

    let selected = if inactive {
        overlay(theme, if glass { 0.10 } else { 0.13 })
    } else if dark {
        tint(accent, 0.04)
    } else {
        shade(accent, 0.03)
    };

    let selected_pressed = if inactive {
        selected
    } else if dark {
        tint(accent, 0.14)
    } else {
        shade(accent, 0.15)
    };

    let neutral_label = if dark {
        if glass {
            rgba(0xFFFFFFF5)
        } else {
            rgb(0xFFFFFF)
        }
    } else if glass || !inactive {
        rgb(0x363636)
    } else {
        rgba(0x000000D9)
    };

    let disabled_label = if dark {
        if glass {
            rgb(0x4C4C4C)
        } else {
            rgba(0xFFFFFF40)
        }
    } else if glass || !inactive {
        rgb(0xB2B2B2)
    } else {
        rgba(0x00000040)
    };

    let selected_label = if disabled {
        if inactive {
            disabled_label
        } else {
            rgba(0xFFFFFF80)
        }
    } else if inactive {
        neutral_label
    } else {
        rgb(0xFFFFFF)
    };

    Palette {
        container,
        separator: overlay(theme, if dark { 0.18 } else { 0.12 }),
        selected,
        selected_pressed,
        unselected_pressed: overlay(theme, if glass { 0.234 } else { 0.16 }),
        label: if disabled {
            disabled_label
        } else {
            neutral_label
        },
        selected_label,
    }
}

fn tint(color: Rgba, amount: f32) -> Rgba {
    Rgba {
        r: color.r + (1.0 - color.r) * amount,
        g: color.g + (1.0 - color.g) * amount,
        b: color.b + (1.0 - color.b) * amount,
        a: color.a,
    }
}

#[derive(IntoElement)]
pub struct SegmentedControl {
    id: Option<SharedString>,
    segments: Vec<SharedString>,
    selected: Option<usize>,
    disabled: bool,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl SegmentedControl {
    pub fn new(segments: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self {
            id: None,
            segments: segments.into_iter().map(Into::into).collect(),
            selected: None,
            disabled: false,
            size: ControlSize::Medium,
            on_change: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size);
        let palette = palette(&theme, self.disabled, !window.is_window_active());
        let base_id = self
            .id
            .unwrap_or_else(|| SharedString::from("segmented-control"));
        let selected = self.selected;
        let separator_top = (metrics.height - metrics.separator_height) / 2.0;

        let segments = self.segments.iter().enumerate().map(|(index, label)| {
            let is_selected = selected == Some(index);
            let background = if is_selected {
                palette.selected
            } else {
                transparent()
            };
            let pressed = if is_selected {
                palette.selected_pressed
            } else {
                palette.unselected_pressed
            };

            let mut segment = div()
                .id(ElementId::Name(SharedString::from(format!(
                    "{base_id}-{index}"
                ))))
                .relative()
                .h_full()
                .min_w(px(metrics.min_segment_width))
                .flex_grow_1()
                .px(px(SEGMENT_PADDING))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(metrics.radius))
                .bg(background)
                .text_style(metrics.label)
                .text_color(if is_selected {
                    palette.selected_label
                } else {
                    palette.label
                })
                .whitespace_nowrap()
                .child(label.clone());

            if index > 0 && !is_selected && selected != Some(index - 1) {
                segment = segment.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(separator_top))
                        .w(px(1.0))
                        .h(px(metrics.separator_height))
                        .bg(palette.separator),
                );
            }

            if self.disabled {
                segment = segment.cursor_default();
            } else {
                segment = segment
                    .cursor_pointer()
                    .active(move |this| this.bg(pressed));
                if let Some(handler) = self.on_change.clone() {
                    segment = segment.on_click(move |_, window, cx| handler(index, window, cx));
                }
            }

            segment
        });

        div()
            .id(ElementId::Name(base_id.clone()))
            .flex()
            .flex_none()
            .h(px(metrics.height))
            .rounded(px(metrics.radius))
            .bg(palette.container)
            .overflow_hidden()
            .children(segments)
    }
}
