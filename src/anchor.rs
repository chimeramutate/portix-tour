//! Where the controls a tour points at are: each anchor notes its bounds
//! as the window lays it out.

use std::collections::HashMap;

use portix_ui::gpui::{self, App, Bounds, Global, IntoElement, ParentElement, Pixels, SharedString, Styled, canvas, div};

/// Bounds noted this frame, and those of the last whole frame.
#[derive(Default)]
struct Anchors {
    now: HashMap<SharedString, Bounds<Pixels>>,
    last: HashMap<SharedString, Bounds<Pixels>>,
}

impl Global for Anchors {}

/// Call first in the root view's render: what the last frame laid out
/// becomes what `anchor_bounds` answers, so a control gone from the screen is gone here too.
pub fn begin_frame(cx: &mut App) {
    let a = cx.default_global::<Anchors>();
    a.last = std::mem::take(&mut a.now);
}

/// `child`, with its bounds noted under `id` for a tour to point at.
pub fn anchor(id: impl Into<SharedString>, child: impl IntoElement) -> gpui::Div {
    let id = id.into();
    div().relative().child(child).child(
        canvas(move |bounds, _, cx| {
            cx.default_global::<Anchors>().now.insert(id, bounds);
        }, |_, _, _, _| {})
        // Pinned to the corner: an absolute child left at its place in the flow
        // would sit after `child`, a whole height too low.
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Where `id` was in the last whole frame, if it was on screen.
pub fn anchor_bounds(id: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.last.get(id).copied()
}

/// Where `id` is in the frame being drawn, once its anchor has been laid out.
pub(crate) fn anchor_now(id: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.now.get(id).copied()
}
