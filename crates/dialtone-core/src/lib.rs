//! Pure logic: rounds in, a verdict and the next probe time out.
//! No network, no clock, no OS calls; every input is passed in so tests run on fixtures.

pub mod display;
pub mod round;
pub mod schedule;
pub mod stats;
pub mod verdict;

pub use display::Display;
pub use round::Round;
pub use schedule::{Power, next_interval_s};
pub use stats::{Stats, summarize, window};
pub use verdict::{Level, Reason, Thresholds, Verdict, evaluate};
