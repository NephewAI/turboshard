//! The `MisspeltName` type, which finds the known name that a mistyped name
//! most likely meant.

/// The minimum similarity, on a scale from 0 to 1, for two names to count as a
/// misspelling.
const MIN_SIMILARITY: f64 = 0.6;

/// # Possibly Misspelt Name
///
/// A name as the user wrote it, which may be a misspelling of a name the config
/// defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MisspeltName<'a>(pub &'a str);

impl MisspeltName<'_> {
    /// # Closest Known Name
    ///
    /// Returns the option closest to the name, or `None` when no option is
    /// similar enough.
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

    /// Builds the lead-in of a suggestion, "did you mean `x`? ", or an empty
    /// string when there is no near name.
    pub(crate) fn lead_in(near: Option<&str>) -> String {
        near.map_or_else(String::new, |near| format!("did you mean `{near}`? "))
    }
}
