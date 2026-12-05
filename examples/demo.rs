//! Three buttons and a tour over them: `cargo run --example demo`.

use portix_tour::{Step, Tour, TourEvent, TourState, anchor, anchor_bounds, begin_frame, overlay};
use portix_ui::gpui::{App, Context, FocusHandle, Render, Window, WindowOptions, div, prelude::*, px, rgb};

struct Demo {
    tour: Option<TourState>,
    focus: FocusHandle,
    done: bool,
}

fn tour() -> Tour {
    let step = |a: &'static str, t: &'static str, b: &'static str| Step { anchor: a.into(), title: t.into(), body: b.into() };
    Tour {
        id: "demo".into(),
        steps: vec![
            step("one", "The first button", "A tour points at one control at a time."),
            step("two", "The second button", "Next, Back and Skip, or the arrow keys, Enter and Esc."),
            step("three", "The third button", "Done ends it; it does not show again until it is cleared."),
        ],
    }
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        begin_frame(cx);
        let p = portix_ui::palette(window);
        if self.tour.is_none() && !self.done {
            self.tour = TourState::start(tour(), |a| anchor_bounds(a, cx).is_some());
            match &self.tour {
                Some(_) => window.focus(&self.focus),
                None => window.refresh(),
            }
        }
        let button = |label: &'static str| div().px_4().py_2().rounded(px(6.)).bg(rgb(p.surface_card)).child(label);
        let entity = cx.entity();
        div()
            .size_full()
            .bg(rgb(p.bg))
            .text_color(rgb(p.text))
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .child(anchor("one", button("One")))
            .child(div().flex().justify_end().child(anchor("two", button("Two"))))
            .child(div().flex_1())
            .child(anchor("three", button("Three")))
            .children(self.tour.as_ref().and_then(|t| {
                overlay(t, p, &self.focus, window, cx, move |e, _, cx| {
                    entity.update(cx, |this, cx| {
                        let t = this.tour.as_mut().unwrap();
                        match e {
                            TourEvent::Back => t.back(),
                            TourEvent::Next if t.next() => {}
                            _ => {
                                // Not saved: the next run shows it again.
                                this.tour = None;
                                this.done = true;
                            }
                        }
                        cx.notify();
                    })
                })
            }))
    }
}

fn main() {
    portix_ui::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|cx| Demo { tour: None, focus: cx.focus_handle(), done: false })
        })
        .unwrap();
        cx.activate(true);
    });
}
