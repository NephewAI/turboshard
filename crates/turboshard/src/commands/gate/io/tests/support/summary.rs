//! The rows of a step summary's table.

/// A step summary.
pub(super) struct FailureSummary<'a>(pub(super) &'a str);

impl FailureSummary<'_> {
    /// The first cell of every data row of the table.
    pub(super) fn first_cells(&self) -> Vec<String> {
        let rows = self.0.lines().filter(|line| line.starts_with("| "));
        rows.skip(2)
            .filter_map(|row| {
                let cell = row.strip_prefix("| ")?.split(" | ").next()?;
                Some(cell.to_owned())
            })
            .collect()
    }
}
