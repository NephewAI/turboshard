//! The levels a log setting takes, which `LevelFilter` has no generator for.

use bolero::{ValueGenerator, one_value_of};
use tracing_subscriber::filter::LevelFilter;

/// A generator of the five levels that a stderr formatter can show.
pub(crate) fn generate_log_levels() -> impl ValueGenerator<Output = LevelFilter>
{
    one_value_of([
        LevelFilter::ERROR,
        LevelFilter::WARN,
        LevelFilter::INFO,
        LevelFilter::DEBUG,
        LevelFilter::TRACE,
    ])
}
