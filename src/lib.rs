//! Coach-mark tours: the window dims, one control is pointed at, a card says
//! what it does. Each tour shows once.

mod anchor;
mod overlay;
mod seen;
mod tour;

pub use anchor::{anchor, anchor_bounds, begin_frame};
pub use overlay::{TourEvent, card_place, overlay};
pub use seen::Seen;
pub use tour::{Step, Tour, TourState};
