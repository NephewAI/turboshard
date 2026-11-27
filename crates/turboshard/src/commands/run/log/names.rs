//! A list of capabilities, comma-separated.

use std::fmt::{self, Display};

use turboshard_plan::CapName;

/// A list of capabilities, comma-separated.
pub(super) struct Names<'a>(pub(super) Vec<&'a CapName>);

impl Display for Names<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<String> =
            self.0.iter().map(ToString::to_string).collect();
        f.write_str(&names.join(", "))
    }
}
