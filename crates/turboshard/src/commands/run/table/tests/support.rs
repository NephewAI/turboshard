//! Shared by the table's properties.

/// How many pipes of a line split cells: those no backslash comes before.
pub(super) fn delimiters(line: &str) -> usize {
    let mut before = ' ';
    let mut found = 0usize;
    for each in line.chars() {
        if each == '|' && before != '\\' {
            found = found.saturating_add(1);
        }
        before = each;
    }
    found
}
