//! The closest known name, as the start of a suggestion.

use std::fmt;

/// A "did you mean" lead-in, empty when there is no near name.
pub(super) struct DidYouMean<'a, T>(pub(super) &'a Option<T>);

impl<T: fmt::Display> fmt::Display for DidYouMean<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .as_ref()
            .map_or(Ok(()), |near| write!(f, "did you mean `{near}`? "))
    }
}
