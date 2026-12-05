//! The tour on screen: the window dimmed but for the control, and a card.

use std::rc::Rc;

use portix_ui::{Palette, alpha, gpui};
use gpui::{
    AnyElement, App, Bounds, BorderStyle, Corner, FocusHandle, FontWeight, KeyDownEvent, MouseButton, Pixels, Point,
    Size, Window, anchored, canvas, deferred, div, fill, outline, point, prelude::*, px, rgb,
};

use crate::anchor::{anchor_bounds, anchor_now};
use crate::tour::TourState;

/// What the person did with the card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TourEvent {
    Next,
    Back,
    Skip,
}

const GAP: f32 = 12.;
const PAD: f32 = 4.;

/// Where the card goes: under the control when it sits in the top half of
/// the window, else over it; the corner says which edge of the card touches.
pub fn card_place(target: Bounds<Pixels>, window: Size<Pixels>) -> (Point<Pixels>, Corner) {
    if target.center().y < window.height / 2. {
        (point(target.left(), target.bottom() + px(GAP)), Corner::TopLeft)
    } else {
        (point(target.left(), target.top() - px(GAP)), Corner::BottomLeft)
    }
}

fn card_button(p: &Palette, id: &'static str, label: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .h(px(28.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .text_sm()
        .cursor_pointer()
        .when(primary, |d| d.bg(rgb(p.accent)).text_color(rgb(p.bg)).font_weight(FontWeight::SEMIBOLD))
        .when(!primary, |d| d.text_color(rgb(p.muted)).hover(|h| h.bg(rgb(p.selected_soft))))
        .child(label)
}

/// The tour's current step over the window, or None while its control has
/// not been laid out yet (render again: the next frame has it).
/// `focus` takes the keys: ← back, → or Enter next, Esc skip.
pub fn overlay(
    state: &TourState,
    p: &'static Palette,
    focus: &FocusHandle,
    window: &Window,
    cx: &App,
    on: impl Fn(TourEvent, &mut Window, &mut App) + 'static,
) -> Option<AnyElement> {
    let step = state.step();
    let target = anchor_bounds(&step.anchor, cx)?;
    let on = Rc::new(on);
    let (n, total) = state.position();
    let last = n == total;
    let (at, corner) = card_place(target, window.viewport_size());
    let anchor_id = step.anchor.clone();

    // Painted from this frame's bounds, so a resize or zoom never shows it astray;
    // if the control moved since the card was placed, the next frame places it again.
    let shade = canvas(
        move |_, window, cx| {
            let now = anchor_now(&anchor_id, cx).unwrap_or(target);
            if now != target {
                // Moved since the card was placed (resize, zoom): place it again next frame.
                window.on_next_frame(|window, _| window.refresh());
            }
            now
        },
        move |win, t, window, _| {
            let hole = t.dilate(px(PAD));
            let dim = alpha(0x000000, 0.6);
            let (l, r, top, bottom) = (hole.left(), hole.right(), hole.top(), hole.bottom());
            for b in [
                Bounds::from_corners(win.origin, point(win.right(), top)),
                Bounds::from_corners(point(win.left(), bottom), win.bottom_right()),
                Bounds::from_corners(point(win.left(), top), point(l, bottom)),
                Bounds::from_corners(point(r, top), point(win.right(), bottom)),
            ] {
                window.paint_quad(fill(b, dim));
            }
            window.paint_quad(outline(hole, rgb(p.accent), BorderStyle::Solid).corner_radii(px(6.)).border_widths(px(2.)));
        },
    )
    .absolute()
    .size_full();

    let send = |e: TourEvent, on: &Rc<dyn Fn(TourEvent, &mut Window, &mut App)>| {
        let on = on.clone();
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| on(e, window, cx)
    };
    let on: Rc<dyn Fn(TourEvent, &mut Window, &mut App)> = on;
    let keys = on.clone();

    let card = div()
        .id("tour-card")
        .occlude()
        .w(px(320.))
        .p_4()
        .flex()
        .flex_col()
        .gap_2()
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(p.border))
        .bg(rgb(p.surface))
        .shadow_lg()
        .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(rgb(p.accent)).child(step.title.clone()))
        .child(div().text_sm().text_color(rgb(p.text)).child(step.body.clone()))
        .child(
            div()
                .mt_2()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().text_xs().text_color(rgb(p.muted)).child(format!("{n}/{total}")))
                .child(card_button(p, "tour-skip", "Skip", false).on_click(send(TourEvent::Skip, &on)))
                .when(n > 1, |d| d.child(card_button(p, "tour-back", "Back", false).on_click(send(TourEvent::Back, &on))))
                .child(card_button(p, "tour-next", if last { "Done" } else { "Next" }, true).on_click(send(TourEvent::Next, &on))),
        );

    Some(
        div()
            .absolute()
            .inset_0()
            .occlude()
            .key_context("Tour")
            .track_focus(focus)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                let event = match e.keystroke.key.as_str() {
                    "left" => TourEvent::Back,
                    "right" | "enter" => TourEvent::Next,
                    "escape" => TourEvent::Skip,
                    _ => return,
                };
                cx.stop_propagation();
                keys(event, window, cx);
            })
            .child(shade)
            .child(deferred(anchored().position(at).anchor(corner).snap_to_window_with_margin(px(8.)).child(card)).with_priority(2))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{bounds, size};

    #[test]
    fn the_card_goes_on_the_side_with_room() {
        let win = size(px(800.), px(600.));
        let top = bounds(point(px(100.), px(40.)), size(px(80.), px(30.)));
        assert_eq!(card_place(top, win), (point(px(100.), px(82.)), Corner::TopLeft));
        let low = bounds(point(px(100.), px(500.)), size(px(80.), px(30.)));
        assert_eq!(card_place(low, win), (point(px(100.), px(488.)), Corner::BottomLeft));
    }
}
