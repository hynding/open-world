//! How fast a program is, as numbers to look at and to compare.
//!
//! Nothing here reads a clock: whoever measures says when things began and ended. A
//! [`Watch`] gathers the spans and gauges of a program while it runs, tells what the last
//! second was like ([`Recent`]) and keeps how every value was spread ([`Measured`]), with
//! the longest frames and what took them ([`LongestFrames`]). A
//! [`SpeedRecord`] is what one run on a fixed way was like, as text that a later version can be
//! held against with [`compare`]. A [`SoakLog`] is what a run of hours was like from minute
//! to minute, and says whether anything grew that should not.

mod compare;
mod longest;
mod record;
mod soak;
mod spread;
mod watch;

pub use compare::{Comparison, Margins, Verdict, compare};
pub use longest::{LongFrame, LongestFrames};
pub use record::{RecordError, SpeedRecord, Summary, read_records};
pub use soak::{Growth, SoakLimits, SoakLog, SoakMinute};
pub use spread::{Measured, Spread};
pub use watch::{Reading, Recent, Watch};
