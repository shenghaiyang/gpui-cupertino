use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, BoxShadow, DispatchPhase, Element, ElementId, Global, GlobalElementId,
    HitboxBehavior, HitboxId, InspectorElementId, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce, Rgba,
    SharedString, Styled, Window, div, px, relative, rgb, rgba,
};

use crate::toggle_metrics::ControlSize;
use crate::util::{overlay, shade};
use crate::{CupertinoTheme, theme};

const TRACK_INSET: f32 = 10.0;
const FILL_THICKNESS: f32 = 4.0;
const TICK_SIZE: f32 = 2.0;
const TICK_COUNT: usize = 5;

type ChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(Default)]
struct DragState {
    active: Option<ElementId>,
}

impl Global for DragState {}

fn is_dragging(cx: &App, id: &ElementId) -> bool {
    cx.try_global::<DragState>()
        .and_then(|state| state.active.as_ref())
        == Some(id)
}

fn set_dragging(cx: &mut App, active: Option<ElementId>) {
    cx.set_global(DragState { active });
}

#[derive(Clone, Copy)]
struct Metrics {
    row_height: f32,
    track_height: f32,
    knob: (f32, f32),
    pressed_knob: (f32, f32),
    tick_gap: f32,
}

impl Metrics {
    fn new(size: ControlSize) -> Self {
        match size {
            ControlSize::Mini => Self {
                row_height: 16.0,
                track_height: 4.0,
                knob: (16.0, 12.0),
                pressed_knob: (20.0, 15.0),
                tick_gap: 2.0,
            },
            ControlSize::Small => Self {
                row_height: 20.0,
                track_height: 4.0,
                knob: (18.0, 14.0),
                pressed_knob: (23.0, 18.0),
                tick_gap: 3.0,
            },
            ControlSize::Medium => Self {
                row_height: 24.0,
                track_height: 6.0,
                knob: (20.0, 16.0),
                pressed_knob: (25.0, 20.0),
                tick_gap: 3.0,
            },
            ControlSize::Large => Self {
                row_height: 28.0,
                track_height: 6.0,
                knob: (24.0, 20.0),
                pressed_knob: (30.0, 25.0),
                tick_gap: 3.0,
            },
            ControlSize::ExtraLarge => Self {
                row_height: 36.0,
                track_height: 6.0,
                knob: (24.0, 20.0),
                pressed_knob: (30.0, 25.0),
                tick_gap: 4.0,
            },
        }
    }
}

struct Palette {
    track: Rgba,
    fill: Rgba,
    knob: Rgba,
    tick: Rgba,
    center_tick: Rgba,
    center_mark: Rgba,
}

fn palette(theme: &CupertinoTheme, pressed: bool, disabled: bool, inactive: bool) -> Palette {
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

    let track = if glass {
        if dark {
            rgba(0xFFFFFF12)
        } else {
            rgba(0x00000041)
        }
    } else {
        overlay(theme, 0.10)
    };

    let fill = if disabled && inactive {
        overlay(theme, 0.05)
    } else if disabled {
        overlay(theme, if dark { 0.03 } else { 0.02 })
    } else if inactive {
        overlay(
            theme,
            if glass {
                if dark { 0.22 } else { 0.15 }
            } else {
                0.10
            },
        )
    } else if pressed {
        if dark {
            tint(accent, 0.08)
        } else {
            shade(accent, 0.08)
        }
    } else {
        accent
    };

    Palette {
        track,
        fill,
        knob: if dark && !glass {
            rgb(0xDEDEDE)
        } else {
            rgb(0xFFFFFF)
        },
        tick: overlay(theme, if disabled { 0.10 } else { 0.25 }),
        center_tick: overlay(theme, if disabled { 0.10 } else { 0.85 }),
        center_mark: overlay(theme, if disabled { 0.12 } else { 0.30 }),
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

fn value_at(bounds: Bounds<Pixels>, position: Point<Pixels>) -> f32 {
    let width = f32::from(bounds.size.width) - TRACK_INSET * 2.0;
    if width <= 0.0 {
        return 0.0;
    }
    let offset = f32::from(position.x - bounds.left()) - TRACK_INSET;
    (offset / width).clamp(0.0, 1.0)
}

#[derive(IntoElement)]
pub struct Slider {
    id: Option<SharedString>,
    value: f32,
    disabled: bool,
    center_biased: bool,
    ticks: bool,
    size: ControlSize,
    on_change: Option<ChangeHandler>,
}

impl Slider {
    pub fn new(value: f32) -> Self {
        Self {
            id: None,
            value: value.clamp(0.0, 1.0),
            disabled: false,
            center_biased: false,
            ticks: false,
            size: ControlSize::Medium,
            on_change: None,
        }
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn center_biased(mut self, center_biased: bool) -> Self {
        self.center_biased = center_biased;
        self
    }

    pub fn ticks(mut self, ticks: bool) -> Self {
        self.ticks = ticks;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(window, cx);
        let metrics = Metrics::new(self.size);
        let id = ElementId::Name(self.id.unwrap_or_else(|| SharedString::from("slider")));
        let pressed = !self.disabled && is_dragging(cx, &id);
        let palette = palette(&theme, pressed, self.disabled, !window.is_window_active());
        let value = self.value;
        let (knob_width, knob_height) = if pressed {
            metrics.pressed_knob
        } else {
            metrics.knob
        };

        let (fill_left, fill_width) = if self.center_biased {
            (value.min(0.5), (value - 0.5).abs())
        } else {
            (0.0, value)
        };

        let center_mark = self.center_biased.then(|| {
            div()
                .absolute()
                .top(px((metrics.track_height - FILL_THICKNESS) / 2.0))
                .left(relative(0.5))
                .ml(px(-1.0))
                .w(px(2.0))
                .h(px(FILL_THICKNESS))
                .rounded(px(1.0))
                .bg(palette.center_mark)
        });

        let ticks = self.ticks.then(|| {
            div()
                .absolute()
                .top(px(metrics.track_height + metrics.tick_gap))
                .left_0()
                .w_full()
                .px(px(1.0))
                .flex()
                .items_start()
                .justify_between()
                .children((0..TICK_COUNT).map(|index| {
                    let center = self.center_biased && index == TICK_COUNT / 2;
                    div()
                        .w(px(TICK_SIZE))
                        .h(px(if center { TICK_SIZE * 2.0 } else { TICK_SIZE }))
                        .rounded(px(TICK_SIZE / 2.0))
                        .bg(if center {
                            palette.center_tick
                        } else {
                            palette.tick
                        })
                }))
        });

        let knob_shadow = if pressed {
            vec![
                BoxShadow::new(px(0.0), px(3.0), rgba(0x0000003D).into()).blur_radius(px(6.0)),
                BoxShadow::new(px(0.0), px(1.0), rgba(0xFFFFFF8C).into())
                    .blur_radius(px(1.0))
                    .inset(),
                BoxShadow::new(px(0.0), px(-1.0), rgba(0x0000001A).into())
                    .blur_radius(px(1.0))
                    .inset(),
            ]
        } else {
            vec![BoxShadow::new(px(0.0), px(0.5), rgba(0x0000001F).into()).blur_radius(px(6.0))]
        };

        let mut knob = div()
            .absolute()
            .top(px((metrics.track_height - knob_height) / 2.0))
            .left(relative(value))
            .ml(px(-knob_width / 2.0))
            .w(px(knob_width))
            .h(px(knob_height))
            .rounded_full()
            .bg(if pressed {
                rgba(0xFFFFFFE0)
            } else {
                palette.knob
            })
            .shadow(knob_shadow);

        if pressed {
            knob = knob.border_1().border_color(rgba(0xD9D9D9E6));
        }

        let track = div()
            .relative()
            .w_full()
            .h(px(metrics.track_height))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h_full()
                    .rounded_full()
                    .bg(palette.track)
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top(px((metrics.track_height - FILL_THICKNESS) / 2.0))
                            .left(relative(fill_left))
                            .w(relative(fill_width))
                            .h(px(FILL_THICKNESS))
                            .rounded_full()
                            .bg(palette.fill),
                    )
                    .children(center_mark),
            )
            .child(knob)
            .children(ticks);

        let row = div()
            .relative()
            .w_full()
            .h(px(metrics.row_height))
            .flex_none()
            .px(px(TRACK_INSET))
            .flex()
            .items_center()
            .child(track);

        SliderSurface {
            id,
            disabled: self.disabled,
            handler: self.on_change,
            hitbox: Rc::new(Cell::new(None)),
            child: row.into_any_element(),
        }
    }
}

struct SliderSurface {
    id: ElementId,
    disabled: bool,
    handler: Option<ChangeHandler>,
    hitbox: Rc<Cell<Option<HitboxId>>>,
    child: AnyElement,
}

impl SliderSurface {
    fn install_listeners(&mut self, bounds: Bounds<Pixels>, window: &mut Window) {
        let Some(handler) = self.handler.clone() else {
            return;
        };
        if self.disabled {
            return;
        }
        let Some(hitbox) = self.hitbox.get() else {
            return;
        };

        window.on_mouse_event({
            let handler = handler.clone();
            let id = self.id.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                set_dragging(cx, Some(id.clone()));
                handler(value_at(bounds, event.position), window, cx);
                window.refresh();
                cx.stop_propagation();
            }
        });

        window.on_mouse_event({
            let handler = handler.clone();
            let id = self.id.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !is_dragging(cx, &id) {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    set_dragging(cx, None);
                    window.refresh();
                    return;
                }
                handler(value_at(bounds, event.position), window, cx);
            }
        });

        window.on_mouse_event({
            let id = self.id.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.button != MouseButton::Left
                    || !is_dragging(cx, &id)
                {
                    return;
                }
                set_dragging(cx, None);
                window.refresh();
            }
        });
    }
}

impl Element for SliderSurface {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.hitbox.set(Some(hitbox.id));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.install_listeners(bounds, window);
        self.child.paint(window, cx);
    }
}
