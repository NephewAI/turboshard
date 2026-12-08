//! Shared test code for the Markdown table properties.

/// Counts the pipes of a line that split cells, which are the pipes without a
/// backslash before them.
pub(crate) fn count_cell_delimiters(line: &str) -> usize {
    let befores = std::iter::once(' ').chain(line.chars());
    befores
        .zip(line.chars())
        .filter(|(before, each)| *each == '|' && *before != '\\')
        .count()
}
