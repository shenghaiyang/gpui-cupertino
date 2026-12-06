use std::ops::Range;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{
    App, Bounds, BoxShadow, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement, IntoElement, KeyDownEvent, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render,
    ShapedLine, SharedString, StatefulInteractiveElement, Style, Styled, TextRun, UTF16Selection,
    UnderlineStyle, Window, div, fill, point, px, relative, rgb, rgba, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::button::control_label;
use crate::toggle_metrics::ControlSize;
use crate::util::with_alpha;
use crate::{CupertinoText, TextStyle, theme};
use crate::{Glyph, glyph};

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn next_id(prefix: &str) -> SharedString {
    SharedString::from(format!(
        "{prefix}-{}",
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFieldStyle {
    Standard,
    Search,
}

#[derive(Clone, Copy)]
struct Metrics {
    height: f32,
    radius: f32,
    padding: f32,
    line_height: f32,
    caret_height: f32,
    label: TextStyle,
    icon_area: f32,
    icon_glyph: f32,
    clear_size: f32,
    clear_margin: f32,
}

impl Metrics {
    fn new(size: ControlSize, style: TextFieldStyle) -> Self {
        let (
            height,
            radius,
            padding,
            caret_height,
            icon_area,
            icon_glyph,
            clear_size,
            clear_margin,
            label,
        ) = match size {
            ControlSize::Mini => (
                16.0,
                4.0,
                6.0,
                14.0,
                17.0,
                13.0,
                13.0,
                2.0,
                TextStyle::new(10.0, 13.0, 510.0),
            ),
            ControlSize::Small => (
                20.0,
                5.0,
                6.0,
                16.0,
                21.0,
                15.0,
                16.0,
                2.5,
                TextStyle::new(11.0, 14.0, 510.0),
            ),
            ControlSize::Medium => (24.0, 6.0, 6.0, 18.0, 21.0, 16.0, 16.0, 4.0, control_label()),
            ControlSize::Large => (28.0, 7.0, 8.0, 18.0, 21.0, 16.0, 16.0, 6.0, control_label()),
            ControlSize::ExtraLarge => (
                36.0,
                9.0,
                10.0,
                18.0,
                21.0,
                16.0,
                16.0,
                8.0,
                control_label(),
            ),
        };
        Self {
            height,
            radius: if style == TextFieldStyle::Search {
                height / 2.0
            } else {
                radius
            },
            padding,
            line_height: f32::from(label.line_height),
            caret_height,
            label,
            icon_area,
            icon_glyph,
            clear_size,
            clear_margin,
        }
    }
}

pub struct TextField {
    id: SharedString,
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    disabled: bool,
    leading_glyph: Option<Glyph>,
    clearable: bool,
    size: ControlSize,
    style: TextFieldStyle,
    on_change: Option<ChangeHandler>,
}

impl TextField {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            id: next_id("text-field"),
            focus_handle: cx.focus_handle(),
            content: SharedString::new_static(""),
            placeholder: SharedString::new_static(""),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
            disabled: false,
            leading_glyph: None,
            clearable: false,
            size: ControlSize::Medium,
            style: TextFieldStyle::Standard,
            on_change: None,
        }
    }

    pub fn search(cx: &mut Context<Self>) -> Self {
        Self::new(cx)
            .style(TextFieldStyle::Search)
            .placeholder("Search")
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.content = value.into();
        self.selected_range = self.content.len()..self.content.len();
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

    pub fn style(mut self, style: TextFieldStyle) -> Self {
        self.style = style;
        self
    }

    pub fn leading_glyph(mut self, glyph: Glyph) -> Self {
        self.leading_glyph = Some(glyph);
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn text(&self) -> SharedString {
        self.content.clone()
    }

    pub fn set_text(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        self.changed(window, cx);
    }

    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_change.clone() {
            handler(self.content.clone(), window, cx);
        }
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(index, _)| (index < offset).then_some(index))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(index, _)| (index > offset).then_some(index))
            .unwrap_or(self.content.len())
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        line.closest_index_for_x(position.x - bounds.left())
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        self.is_selecting = true;
        window.request_virtual_keyboard();
        let index = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.select_to(index, window, cx);
        } else {
            self.move_to(index, window, cx);
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let index = self.index_for_mouse_position(event.position);
            self.select_to(index, window, cx);
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let keystroke = &event.keystroke;
        let command = keystroke.modifiers.platform;
        let shift = keystroke.modifiers.shift;
        match keystroke.key.as_str() {
            "backspace" => {
                if self.selected_range.is_empty() {
                    let previous = self.previous_boundary(self.cursor_offset());
                    if previous == self.cursor_offset() {
                        return;
                    }
                    self.select_to(previous, window, cx);
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "delete" => {
                if self.selected_range.is_empty() {
                    let next = self.next_boundary(self.cursor_offset());
                    if next == self.cursor_offset() {
                        return;
                    }
                    self.select_to(next, window, cx);
                }
                self.replace_text_in_range(None, "", window, cx);
            }
            "left" => {
                let target = if self.selected_range.is_empty() {
                    self.previous_boundary(self.cursor_offset())
                } else {
                    self.selected_range.start
                };
                if shift {
                    self.select_to(target, window, cx);
                } else {
                    self.move_to(target, window, cx);
                }
            }
            "right" => {
                let target = if self.selected_range.is_empty() {
                    self.next_boundary(self.cursor_offset())
                } else {
                    self.selected_range.end
                };
                if shift {
                    self.select_to(target, window, cx);
                } else {
                    self.move_to(target, window, cx);
                }
            }
            "home" => {
                if shift {
                    self.select_to(0, window, cx);
                } else {
                    self.move_to(0, window, cx);
                }
            }
            "end" => {
                let end = self.content.len();
                if shift {
                    self.select_to(end, window, cx);
                } else {
                    self.move_to(end, window, cx);
                }
            }
            "a" if command => {
                self.move_to(0, window, cx);
                let end = self.content.len();
                self.select_to(end, window, cx);
            }
            "c" if command => {
                if !self.selected_range.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.content[self.selected_range.clone()].to_string(),
                    ));
                }
            }
            "x" if command => {
                if !self.selected_range.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.content[self.selected_range.clone()].to_string(),
                    ));
                    self.replace_text_in_range(None, "", window, cx);
                }
            }
            "v" if command => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.replace_text_in_range(None, &text.replace('\n', " "), window, cx);
                }
            }
            _ => {}
        }
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for character in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += character.len_utf16();
            utf8_offset += character.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for character in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += character.len_utf8();
            utf16_offset += character.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }
}

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content = SharedString::from(
            self.content[0..range.start].to_owned() + new_text + &self.content[range.end..],
        );
        let cursor = range.start + new_text.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        self.changed(window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        self.content = SharedString::from(
            self.content[0..range.start].to_owned() + new_text + &self.content[range.end..],
        );
        self.marked_range = if new_text.is_empty() {
            None
        } else {
            Some(range.start..range.start + new_text.len())
        };

        let insertion_start = self.offset_to_utf16(range.start);
        let inserted_length = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start + selected.start.min(inserted_length)
                        ..insertion_start + selected.end.min(inserted_length)),
                )
            })
            .unwrap_or_else(|| {
                let cursor = range.start + new_text.len();
                cursor..cursor
            });
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        self.changed(window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        if layout.text != self.content {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + layout.x_for_index(range.start),
                bounds.top(),
            ),
            point(
                bounds.left() + layout.x_for_index(range.end),
                bounds.bottom(),
            ),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&position)?;
        let layout = self.last_layout.as_ref()?;
        if layout.text != self.content {
            return None;
        }
        let index = layout.closest_index_for_x(line_point.x);
        Some(self.offset_to_utf16(index))
    }
}

struct TextElement {
    field: Entity<TextField>,
    height: Pixels,
    caret_height: Pixels,
    text_color: Hsla,
    placeholder_color: Hsla,
    selection_color: Hsla,
    cursor_color: Hsla,
}

struct PrepaintState {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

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
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = self.height.into();
        (window.request_layout(style, [], cx), ())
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
        let field = self.field.read(cx);
        let content = field.content.clone();
        let selected_range = field.selected_range.clone();
        let cursor = field.cursor_offset();
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (field.placeholder.clone(), self.placeholder_color)
        } else {
            (content, self.text_color)
        };

        let run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match field.marked_range.as_ref() {
            Some(marked) => vec![
                TextRun {
                    len: marked.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len() - marked.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect(),
            None => vec![run],
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let (selection, cursor_quad) = if selected_range.is_empty() {
            let cursor_x = line.x_for_index(cursor);
            let caret_top = bounds.center().y - self.caret_height / 2.0;
            (
                None,
                Some(
                    fill(
                        Bounds::new(
                            point(bounds.left() + cursor_x, caret_top),
                            size(px(2.0), self.caret_height),
                        ),
                        self.cursor_color,
                    )
                    .corner_radii(px(1.0)),
                ),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start),
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end),
                            bounds.bottom(),
                        ),
                    ),
                    self.selection_color,
                )),
                None,
            )
        };

        PrepaintState {
            line: Some(line),
            cursor: cursor_quad,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.field.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.field.clone()),
            cx,
        );

        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection);
        }
        if let Some(line) = prepaint.line.take() {
            line.paint(
                bounds.origin,
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            )
            .ok();

            if focus_handle.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }

            let field = self.field.clone();
            field.update(cx, |field, _| {
                field.last_layout = Some(line);
                field.last_bounds = Some(bounds);
            });
        }
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme(window, cx);
        let dark = theme.appearance.is_dark();
        let accent = theme.colors.system_accent();
        let focused = self.focus_handle.is_focused(window);
        let metrics = Metrics::new(self.size, self.style);
        let search = self.style == TextFieldStyle::Search;
        let clear_visible = (self.clearable || search) && !self.content.is_empty();

        let background = if dark { rgb(0x1E1E1E) } else { rgb(0xFFFFFF) };
        let background = if self.disabled {
            with_alpha(background, 0.5)
        } else {
            background
        };
        let border = if dark {
            rgba(0xFFFFFF0A)
        } else if self.disabled {
            rgba(0x0000000A)
        } else {
            rgba(0x0000000D)
        };
        let value_color = if search {
            if dark {
                rgba(0xFFFFFFF5)
            } else {
                rgb(0x363636)
            }
        } else if self.disabled {
            theme.colors.tertiary_label
        } else {
            theme.colors.label
        };
        let placeholder_color = if search {
            if dark { rgb(0x8A8A8A) } else { rgb(0x737373) }
        } else {
            theme.colors.tertiary_label
        };
        let trailing = if clear_visible {
            metrics.clear_margin
        } else {
            metrics.padding
        };

        let mut container = div()
            .id(ElementId::Name(self.id.clone()))
            .h(px(metrics.height))
            .pl(px(metrics.padding))
            .pr(px(trailing))
            .rounded(px(metrics.radius))
            .bg(background)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .gap(px(3.0))
            .text_style(metrics.label)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_key_down(cx.listener(Self::on_key_down));

        if !self.disabled {
            container = container
                .track_focus(&self.focus_handle)
                .cursor(CursorStyle::IBeam);
        } else {
            container = container.cursor_default();
        }

        if focused && !self.disabled {
            container = container.border_color(accent.opacity(0.5)).shadow(vec![
                BoxShadow::new(px(0.0), px(0.0), accent.opacity(0.5).into()).spread_radius(px(3.5)),
            ]);
        }

        if search {
            let icon_color = if dark {
                rgba(0xFFFFFFF5)
            } else {
                rgb(0x363636)
            };
            container = container.child(
                div()
                    .w(px(metrics.icon_area))
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(glyph(Glyph::Search, icon_color, px(metrics.icon_glyph))),
            );
        } else if let Some(glyph_kind) = self.leading_glyph {
            container = container.child(glyph(
                glyph_kind,
                theme.colors.secondary_label,
                px(metrics.icon_glyph),
            ));
        }

        container = container.child(div().flex_1().child(TextElement {
            field: cx.entity(),
            height: px(metrics.line_height),
            caret_height: px(metrics.caret_height),
            text_color: value_color.into(),
            placeholder_color: placeholder_color.into(),
            selection_color: accent.opacity(0.25).into(),
            cursor_color: accent.into(),
        }));

        if clear_visible {
            let clear_color = if dark { rgb(0x8A8A8A) } else { rgb(0x737373) };
            let dot = metrics.clear_size - 3.0;
            container = container.child(
                div()
                    .id(ElementId::Name(SharedString::from(format!(
                        "{}-clear",
                        self.id
                    ))))
                    .flex_none()
                    .w(px(metrics.clear_size))
                    .h(px(metrics.clear_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .w(px(dot))
                            .h(px(dot))
                            .rounded_full()
                            .bg(clear_color)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(glyph(Glyph::Close, background, px(dot * 0.52))),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_text("", window, cx);
                    })),
            );
        }

        container
    }
}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}
