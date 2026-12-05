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
        canvas(move |bounds, window, cx| {
            // Scrolled or clipped out of sight, it is not on screen.
            let Some(seen) = visible(bounds, window.content_mask().bounds) else { return };
            let a = cx.default_global::<Anchors>();
            if !a.last.contains_key(&id) {
                // Newly on screen: one more frame lets a tour waiting for it start.
                window.on_next_frame(|window, _| window.refresh());
            }
            a.now.insert(id, seen);
        }, |_, _, _, _| {})
        // Pinned to the corner: an absolute child left at its place in the flow
        // would sit after `child`, a whole height too low.
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// The part of `bounds` inside `mask`, if any of it is.
pub(crate) fn visible(bounds: Bounds<Pixels>, mask: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let b = bounds.intersect(&mask);
    (b.size.width > Pixels::ZERO && b.size.height > Pixels::ZERO).then_some(b)
}

/// Where `id` was in the last whole frame, if it was on screen.
pub fn anchor_bounds(id: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.last.get(id).copied()
}

/// Where `id` is in the frame being drawn, once its anchor has been laid out.
pub(crate) fn anchor_now(id: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.now.get(id).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use portix_ui::gpui::{bounds, point, px, size};

    #[test]
    fn controls_scrolled_out_of_sight_are_not_on_screen() {
        let mask = bounds(point(px(0.), px(0.)), size(px(300.), px(400.)));
        let half = bounds(point(px(10.), px(380.)), size(px(100.), px(40.)));
        assert_eq!(visible(half, mask), Some(bounds(point(px(10.), px(380.)), size(px(100.), px(20.)))));
        assert_eq!(visible(bounds(point(px(10.), px(450.)), size(px(100.), px(40.))), mask), None);
    }
}
