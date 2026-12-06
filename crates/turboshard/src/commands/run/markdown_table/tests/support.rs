//! Shared by the table's properties.

/// How many pipes of a line split cells: those no backslash comes before.
pub(super) fn count_cell_delimiters(line: &str) -> usize {
    let befores = std::iter::once(' ').chain(line.chars());
    befores
        .zip(line.chars())
        .filter(|(before, each)| *each == '|' && *before != '\\')
        .count()
}
