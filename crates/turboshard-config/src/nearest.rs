//! The closest known name to a misspelt one.

/// How alike two names must be to count as a misspelling, out of 1.
const ALIKE: f64 = 0.6;

/// A name a person likely meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NearestName;

impl NearestName {
    /// The option closest to `given`, if any is close enough.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::NearestName;
    ///
    /// let known = ["browser", "postgres"];
    /// let near = NearestName::find_nearest("brwoser", known);
    /// assert_eq!(near, Some("browser"));
    /// assert_eq!(NearestName::find_nearest("zzz", known), None);
    /// ```
    pub fn find_nearest<'a>(
        given: &str,
        options: impl IntoIterator<Item = &'a str>,
    ) -> Option<&'a str> {
        options
            .into_iter()
            .map(|option| {
                let alike =
                    strsim::normalized_damerau_levenshtein(given, option);
                (alike, option)
            })
            .filter(|(alike, _)| *alike >= ALIKE)
            .max_by(|(left, _), (right, _)| left.total_cmp(right))
            .map(|(_, option)| option)
    }
}
