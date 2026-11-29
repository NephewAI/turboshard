//! The closest known name to a misspelt one.

/// How alike two names must be to count as a misspelling, out of 1.
const ALIKE: f64 = 0.6;

/// A name, borrowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BorrowedName<'a>(pub &'a str);

/// A name a person likely meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NearestName;

impl NearestName {
    /// The option closest to `given`, if any is close enough.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::{NearestName, BorrowedName};
    ///
    /// let known = [BorrowedName("browser"), BorrowedName("postgres")];
    /// assert_eq!(
    ///     NearestName::find_nearest(BorrowedName("brwoser"), known),
    ///     Some(BorrowedName("browser")),
    /// );
    /// assert_eq!(NearestName::find_nearest(BorrowedName("zzz"), known), None);
    /// ```
    pub fn find_nearest<'a>(
        given: BorrowedName<'_>,
        options: impl IntoIterator<Item = BorrowedName<'a>>,
    ) -> Option<BorrowedName<'a>> {
        options
            .into_iter()
            .map(|option| {
                let alike =
                    strsim::normalized_damerau_levenshtein(given.0, option.0);
                (alike, option)
            })
            .filter(|(alike, _)| *alike >= ALIKE)
            .max_by(|(left, _), (right, _)| left.total_cmp(right))
            .map(|(_, option)| option)
    }
}
