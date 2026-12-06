use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Window,
};

#[derive(Clone, Default)]
pub struct BoundsCell(Rc<RefCell<Option<Bounds<Pixels>>>>);

impl BoundsCell {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self) -> Option<Bounds<Pixels>> {
        *self.0.borrow()
    }

    fn set(&self, bounds: Bounds<Pixels>) {
        *self.0.borrow_mut() = Some(bounds);
    }
}

pub struct TrackBounds {
    cell: BoundsCell,
    child: AnyElement,
}

pub fn track_bounds(cell: &BoundsCell, child: impl IntoElement) -> TrackBounds {
    TrackBounds {
        cell: cell.clone(),
        child: child.into_any_element(),
    }
}

impl Element for TrackBounds {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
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
        self.cell.set(bounds);
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
