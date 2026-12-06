use gpui::{
    Bounds, IntoElement, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Rgba, StrokeOptions,
    Styled, Window, canvas, point, px,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    ChevronUp,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUpDown,
    Check,
    Dash,
    Plus,
    Minus,
    Close,
    Search,
}

pub fn glyph_inherit(kind: Glyph, size: Pixels) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| draw(kind, window.text_style().color.into(), bounds, window),
    )
    .size(size)
}

pub fn glyph(kind: Glyph, color: impl Into<Rgba>, size: Pixels) -> impl IntoElement {
    let color = color.into();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| draw(kind, color, bounds, window),
    )
    .size(size)
}

fn stroke_builder(width: Pixels) -> PathBuilder {
    PathBuilder::stroke(width).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: f32::from(width),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: 4.0,
    }))
}

fn draw(kind: Glyph, color: Rgba, bounds: Bounds<Pixels>, window: &mut Window) {
    let center = bounds.center();
    let unit = f32::from(bounds.size.width.min(bounds.size.height));
    let at = |x: f32, y: f32| point(center.x + px(unit * x), center.y + px(unit * y));
    let mut builder = stroke_builder(px((unit * 0.1).max(1.0)));

    match kind {
        Glyph::ChevronDown => {
            builder.move_to(at(-0.22, -0.1));
            builder.line_to(at(0.0, 0.1));
            builder.line_to(at(0.22, -0.1));
        }
        Glyph::ChevronUp => {
            builder.move_to(at(-0.22, 0.1));
            builder.line_to(at(0.0, -0.1));
            builder.line_to(at(0.22, 0.1));
        }
        Glyph::ChevronLeft => {
            builder.move_to(at(0.1, -0.22));
            builder.line_to(at(-0.1, 0.0));
            builder.line_to(at(0.1, 0.22));
        }
        Glyph::ChevronRight => {
            builder.move_to(at(-0.1, -0.22));
            builder.line_to(at(0.1, 0.0));
            builder.line_to(at(-0.1, 0.22));
        }
        Glyph::ChevronUpDown => {
            builder.move_to(at(-0.18, -0.1));
            builder.line_to(at(0.0, -0.26));
            builder.line_to(at(0.18, -0.1));
            builder.move_to(at(-0.18, 0.1));
            builder.line_to(at(0.0, 0.26));
            builder.line_to(at(0.18, 0.1));
        }
        Glyph::Check => {
            builder.move_to(at(-0.26, 0.02));
            builder.line_to(at(-0.08, 0.2));
            builder.line_to(at(0.28, -0.18));
        }
        Glyph::Dash => {
            builder.move_to(at(-0.2, 0.0));
            builder.line_to(at(0.2, 0.0));
        }
        Glyph::Plus => {
            builder.move_to(at(-0.22, 0.0));
            builder.line_to(at(0.22, 0.0));
            builder.move_to(at(0.0, -0.22));
            builder.line_to(at(0.0, 0.22));
        }
        Glyph::Minus => {
            builder.move_to(at(-0.22, 0.0));
            builder.line_to(at(0.22, 0.0));
        }
        Glyph::Close => {
            builder.move_to(at(-0.2, -0.2));
            builder.line_to(at(0.2, 0.2));
            builder.move_to(at(0.2, -0.2));
            builder.line_to(at(-0.2, 0.2));
        }
        Glyph::Search => {
            let radius = unit * 0.2;
            let circle = at(-0.06, -0.06);
            let steps = 24;
            for index in 0..=steps {
                let angle = index as f32 / steps as f32 * std::f32::consts::TAU;
                let target = point(
                    circle.x + px(radius * angle.cos()),
                    circle.y + px(radius * angle.sin()),
                );
                if index == 0 {
                    builder.move_to(target);
                } else {
                    builder.line_to(target);
                }
            }
            builder.move_to(at(0.1, 0.1));
            builder.line_to(at(0.28, 0.28));
        }
    }

    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}
