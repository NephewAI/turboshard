//! One line of a table.

use std::fmt::{self, Display};

use super::Cell;

/// One line of a table: cells between pipes.
pub(super) struct Line<'a>(pub(super) &'a [Cell]);

impl Display for Line<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("|")?;
        self.0.iter().try_for_each(|cell| write!(f, " {cell} |"))
    }
}
