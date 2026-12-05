//! Coach-mark tours: the window dims, one control is pointed at, a card says
//! what it does. Each tour shows once.

mod seen;
mod tour;

pub use seen::Seen;
pub use tour::{Step, Tour, TourState};
