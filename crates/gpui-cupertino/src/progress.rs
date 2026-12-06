use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, ElementId, InteractiveElement, IntoElement, LineCap,
    LineJoin, ParentElement, Path, PathBuilder, PathStyle, Pixels, Point, RenderOnce, Rgba,
    SharedString, StrokeOptions, Styled, Window, canvas, div, point, px, relative, rgb,
};

use crate::util::overlay;
use crate::{CupertinoTheme, theme};

const SPINNER_ALPHAS: [f32; 8] = [0.55, 0.06, 0.13, 0.20, 0.27, 0.34, 0.41, 0.48];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressSize {
    Small,
    Medium,
}

impl ProgressSize {
    fn linear_height(self) -> f32 {
        match self {
            Self::Small => 6.0,
            Self::Medium => 10.0,
        }
    }

    fn circular_size(self) -> f32 {
        match self {
            Self::Small => 16.0,
            Self::Medium => 32.0,
        }
    }

    fn spinner_geometry(self) -> (f32, f32, f32) {
        match self {
            Self::Small => (2.0, 5.0, 5.5),
            Self::Medium => (4.0, 10.0, 11.0),
        }
    }
}

fn track_color(theme: &CupertinoTheme) -> Rgba {
    overlay(
        theme,
        if theme.appearance.is_dark() {
            0.08
        } else {
            0.06
        },
    )
}

#[derive(IntoElement)]
pub struct LinearProgressIndicator {
    id: Option<SharedString>,
    value: f32,
    size: ProgressSize,
}

impl LinearProgressIndicator {
    pub fn new(value: f32) -> Self {
        Self {
            id: None,
            value: value.clamp(0.0, 1.0),
            size: ProgressSize::Medium,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for LinearProgressIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let height = self.size.linear_height();
        let id = ElementId::Name(
            self.id
                .unwrap_or_else(|| SharedString::from("linear-progress-indicator")),
        );

        div()
            .id(id)
            .w_full()
            .h(px(height))
            .rounded(px(height / 2.0))
            .bg(track_color(&theme))
            .relative()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .h_full()
                    .w(relative(self.value))
                    .min_w(px(height))
                    .rounded(px(height / 2.0))
                    .bg(theme.colors.system_accent()),
            )
    }
}

#[derive(IntoElement)]
pub struct LinearLoadingIndicator {
    id: Option<SharedString>,
    size: ProgressSize,
}

impl LinearLoadingIndicator {
    pub fn new() -> Self {
        Self {
            id: None,
            size: ProgressSize::Medium,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }
}

impl Default for LinearLoadingIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for LinearLoadingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let height = self.size.linear_height();
        let id = self
            .id
            .unwrap_or_else(|| SharedString::from("linear-loading-indicator"));
        let segment_id = ElementId::Name(SharedString::from(format!("{}-segment", id)));

        div()
            .id(ElementId::Name(id))
            .w_full()
            .h(px(height))
            .rounded(px(height / 2.0))
            .bg(track_color(&theme))
            .relative()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(-0.6))
                    .h_full()
                    .w(relative(0.6))
                    .rounded(px(height / 2.0))
                    .bg(theme.colors.system_accent())
                    .with_animation(
                        segment_id,
                        Animation::new(Duration::from_millis(1500)).repeat(),
                        move |this, progress| this.left(relative(progress * 1.6 - 0.6)),
                    ),
            )
    }
}

#[derive(IntoElement)]
pub struct CircularProgressIndicator {
    id: Option<SharedString>,
    value: f32,
    size: ProgressSize,
}

impl CircularProgressIndicator {
    pub fn new(value: f32) -> Self {
        Self {
            id: None,
            value: value.clamp(0.0, 1.0),
            size: ProgressSize::Medium,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for CircularProgressIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let size = px(self.size.circular_size());
        let track = track_color(&theme);
        let accent = theme.colors.system_accent();
        let value = self.value;

        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| draw_determinate_ring(bounds, track, accent, value, window),
        )
        .size(size)
    }
}

#[derive(IntoElement)]
pub struct CircularLoadingIndicator {
    id: Option<SharedString>,
    size: ProgressSize,
}

impl CircularLoadingIndicator {
    pub fn new() -> Self {
        Self {
            id: None,
            size: ProgressSize::Medium,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }
}

impl Default for CircularLoadingIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CircularLoadingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let size = px(self.size.circular_size());
        let geometry = self.size.spinner_geometry();
        let dark = theme.appearance.is_dark();
        let id = ElementId::Name(
            self.id
                .unwrap_or_else(|| SharedString::from("circular-loading-indicator")),
        );
        let spin = Rc::new(Cell::new(0.0f32));
        let paint_spin = spin.clone();
        let animate_spin = spin.clone();

        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                draw_spinner(bounds, dark, geometry, paint_spin.get(), window)
            },
        )
        .size(size)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(1200)).repeat(),
            move |this, progress| {
                animate_spin.set(progress * TAU);
                this
            },
        )
    }
}

fn stroke_path(
    center: Point<Pixels>,
    radius: f32,
    start: f32,
    sweep: f32,
    stroke: f32,
    cap: LineCap,
) -> Option<Path> {
    if sweep <= 0.0 {
        return None;
    }
    let mut builder =
        PathBuilder::stroke(px(stroke)).with_style(PathStyle::Stroke(StrokeOptions {
            line_width: stroke,
            line_cap: cap,
            line_join: LineJoin::Round,
            miter_limit: 4.0,
        }));
    let steps = ((sweep / TAU) * 96.0).ceil().max(2.0) as usize;
    for index in 0..=steps {
        let angle = start + sweep * index as f32 / steps as f32;
        let target = point(
            center.x + px(radius * angle.cos()),
            center.y + px(radius * angle.sin()),
        );
        if index == 0 {
            builder.move_to(target);
        } else {
            builder.line_to(target);
        }
    }
    builder.build().ok()
}

fn draw_determinate_ring(
    bounds: Bounds<Pixels>,
    track: Rgba,
    accent: Rgba,
    value: f32,
    window: &mut Window,
) {
    let center = bounds.center();
    let unit = f32::from(bounds.size.width.min(bounds.size.height));
    let radius = unit / 2.0 - 2.5;
    let stroke = 5.0;

    if let Some(path) = stroke_path(center, radius, 0.0, TAU, stroke, LineCap::Butt) {
        window.paint_path(path, track);
    }

    if value <= 0.0 {
        if let Some(path) = stroke_path(center, radius, -PI / 2.0, 0.001, stroke, LineCap::Round) {
            window.paint_path(path, accent);
        }
    } else if value >= 1.0 {
        if let Some(path) = stroke_path(center, radius, 0.0, TAU, stroke, LineCap::Butt) {
            window.paint_path(path, accent);
        }
    } else if let Some(path) = stroke_path(
        center,
        radius,
        -PI / 2.0,
        TAU * value,
        stroke,
        LineCap::Round,
    ) {
        window.paint_path(path, accent);
    }
}

fn draw_spinner(
    bounds: Bounds<Pixels>,
    dark: bool,
    (width, length, radius): (f32, f32, f32),
    spin: f32,
    window: &mut Window,
) {
    let center = bounds.center();
    let half_line = (length - width) / 2.0;
    let base = if dark { rgb(0xFFFFFF) } else { rgb(0x000000) };

    for (index, alpha) in SPINNER_ALPHAS.iter().enumerate() {
        let angle = -PI / 2.0 + spin + index as f32 * (TAU / 8.0);
        let (sin, cos) = angle.sin_cos();
        let dx = px(radius * cos);
        let dy = px(radius * sin);
        let hx = px(half_line * cos);
        let hy = px(half_line * sin);

        let mut builder =
            PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                miter_limit: 4.0,
            }));
        builder.move_to(point(center.x + dx - hx, center.y + dy - hy));
        builder.line_to(point(center.x + dx + hx, center.y + dy + hy));
        if let Ok(path) = builder.build() {
            window.paint_path(path, Rgba { a: *alpha, ..base });
        }
    }
}
