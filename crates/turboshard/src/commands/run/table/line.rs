//! One line of a table.

use std::fmt::{self, Display};

use super::TableCell;

/// One line of a table: cells between pipes.
pub(super) struct TableLine<'a>(pub(super) &'a [TableCell]);

impl Display for TableLine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("|")?;
        self.0.iter().try_for_each(|cell| write!(f, " {cell} |"))
    }
}
