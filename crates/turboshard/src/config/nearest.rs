//! The closest known name to a misspelt one.

/// How alike two names must be to count as a misspelling, out of 1.
const ALIKE: f64 = 0.6;

/// A name, borrowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word<'a>(pub &'a str);

/// A name a person likely meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nearest;

impl Nearest {
    /// The option closest to `given`, if any is close enough.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Nearest, Word};
    ///
    /// let known = [Word("browser"), Word("postgres")];
    /// assert_eq!(Nearest::of(Word("brwoser"), known), Some(Word("browser")));
    /// assert_eq!(Nearest::of(Word("zzz"), known), None);
    /// ```
    pub fn of<'a>(
        given: Word<'_>,
        options: impl IntoIterator<Item = Word<'a>>,
    ) -> Option<Word<'a>> {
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
