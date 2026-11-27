//! A time since the shard began.

use std::fmt::{self, Display};
use std::time::Duration;

/// A time since the shard began, as `12.8 s`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Elapsed(pub Duration);

impl Display for Elapsed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:>6.1} s", self.0.as_secs_f64())
    }
}
