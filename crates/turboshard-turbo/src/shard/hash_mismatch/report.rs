//! How the causes of a hash mismatch read in the error.

use std::fmt::{self, Display};

use super::cause::HashCause;

/// The most entries that a cause lists before it counts the rest.
const MAX_LISTED: usize = 20;

/// The line above the dependency tasks whose hash differs.
const DEPENDENCIES_HEADER: &str =
    "dependency task hashes differ, and this task's hash includes them:";

/// A header line followed by up to [`MAX_LISTED`] entries, one to a line, and
/// a count of the rest.
struct Listing<'a, Item> {
    /// The line above the entries.
    header: &'a str,
    /// The entries.
    items: &'a [Item],
}

impl<Item: Display> Display for Listing<'_, Item> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.header)?;
        self.items
            .iter()
            .take(MAX_LISTED)
            .try_for_each(|item| write!(f, "\n      {item}"))?;
        let rest = self.items.len().saturating_sub(MAX_LISTED);
        if rest == 0 {
            Ok(())
        } else {
            write!(f, "\n      ... and {rest} more")
        }
    }
}

impl Display for HashCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Part(change) => change.fmt(f),
            Self::Dependencies(items) => Listing {
                header: DEPENDENCIES_HEADER,
                items,
            }
            .fmt(f),
            Self::Inputs(items) => Listing {
                header: "input files differ:",
                items,
            }
            .fmt(f),
            Self::InputsUnreadable(reason) => write!(
                f,
                "input files were not compared, because the commit couldn't \
                 be checked out and walked here: {reason}"
            ),
            Self::Env(items) => Listing {
                header: "hashed env vars differ:",
                items,
            }
            .fmt(f),
        }
    }
}

/// # Hash Cause Report
///
/// The causes of a hash mismatch as the lines under the error's first two,
/// each starting with a line break.
#[derive(Debug)]
pub struct CauseReport<'a>(pub &'a [HashCause]);

impl Display for CauseReport<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            f.write_str(
                "\n   no component that this shard can compare differs: the \
                 input files, the dependencies and the stored component \
                 hashes all match",
            )
        } else {
            self.0
                .iter()
                .try_for_each(|cause| write!(f, "\n   {cause}"))
        }
    }
}
