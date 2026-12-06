//! A name as written, and the known name it was probably meant to be.

/// How alike two names must be to count as a misspelling, out of 1.
const MIN_SIMILARITY: f64 = 0.6;

/// A name as written, which may misspell a known one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MisspeltName<'a>(pub &'a str);

impl MisspeltName<'_> {
    /// The option closest to the name, if any is close enough.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::MisspeltName;
    ///
    /// let known = ["browser", "postgres"];
    /// let near = MisspeltName("brwoser").find_closest(known);
    /// assert_eq!(near, Some("browser"));
    /// assert_eq!(MisspeltName("zzz").find_closest(known), None);
    /// ```
    pub fn find_closest<'o>(
        &self,
        options: impl IntoIterator<Item = &'o str>,
    ) -> Option<&'o str> {
        options
            .into_iter()
            .map(|option| {
                let similarity =
                    strsim::normalized_damerau_levenshtein(self.0, option);
                (similarity, option)
            })
            .filter(|(similarity, _)| *similarity >= MIN_SIMILARITY)
            .max_by(|(left, _), (right, _)| left.total_cmp(right))
            .map(|(_, option)| option)
    }

    /// The lead-in of a suggestion: "did you mean `x`? ", or nothing.
    pub(crate) fn lead_in(near: Option<&str>) -> String {
        near.map_or_else(String::new, |near| format!("did you mean `{near}`? "))
    }
}
