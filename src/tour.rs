//! A tour and where it has got to.

use portix_ui::gpui::SharedString;

/// One control pointed at, by its anchor id, and what to say about it.
#[derive(Clone)]
pub struct Step {
    pub anchor: SharedString,
    pub title: SharedString,
    pub body: SharedString,
}

#[derive(Clone)]
pub struct Tour {
    pub id: SharedString,
    pub steps: Vec<Step>,
}

/// A tour being shown: the steps whose controls were on screen, and the one at.
pub struct TourState {
    tour: Tour,
    shown: Vec<usize>,
    at: usize,
}

impl TourState {
    /// The tour with only the steps `on_screen` finds; none found, no tour.
    pub fn start(tour: Tour, on_screen: impl Fn(&str) -> bool) -> Option<TourState> {
        let shown: Vec<usize> = tour.steps.iter().enumerate().filter(|(_, s)| on_screen(&s.anchor)).map(|(i, _)| i).collect();
        (!shown.is_empty()).then_some(TourState { tour, shown, at: 0 })
    }

    pub fn id(&self) -> &str {
        &self.tour.id
    }

    pub fn step(&self) -> &Step {
        &self.tour.steps[self.shown[self.at]]
    }

    /// The step's number from 1, and how many there are.
    pub fn position(&self) -> (usize, usize) {
        (self.at + 1, self.shown.len())
    }

    /// On to the next step; false when this was the last, so the tour is done.
    pub fn next(&mut self) -> bool {
        if self.at + 1 < self.shown.len() {
            self.at += 1;
            true
        } else {
            false
        }
    }

    pub fn back(&mut self) {
        self.at = self.at.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tour(anchors: &[&'static str]) -> Tour {
        Tour { id: "t".into(), steps: anchors.iter().map(|a| Step { anchor: (*a).into(), title: "".into(), body: "".into() }).collect() }
    }

    #[test]
    fn steps_off_screen_are_left_out() {
        let s = TourState::start(tour(&["a", "b", "c"]), |a| a != "b").unwrap();
        assert_eq!(s.position(), (1, 2));
    }

    #[test]
    fn no_step_on_screen_means_no_tour() {
        assert!(TourState::start(tour(&["a"]), |_| false).is_none());
    }

    #[test]
    fn next_and_back_walk_the_steps() {
        let mut s = TourState::start(tour(&["a", "b"]), |_| true).unwrap();
        s.back();
        assert_eq!(s.step().anchor, "a");
        assert!(s.next());
        assert_eq!(s.position(), (2, 2));
        assert_eq!(s.step().anchor, "b");
        assert!(!s.next());
        assert_eq!(s.id(), "t");
    }
}
