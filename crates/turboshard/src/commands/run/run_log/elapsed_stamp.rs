//! A time since the shard began, as the log writes it.

use std::time::Duration;

/// A time since the shard began, as `12.8 s`.
pub(in crate::commands::run) fn format_stamp(since: Duration) -> String {
    format!("{:>6.1} s", since.as_secs_f64())
}
