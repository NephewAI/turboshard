//! This module holds the properties of line and column numbers.
use bolero::check;

use super::{SourceColumn, SourceLine};

#[test]
fn a_line_and_a_column_count_from_one_saturate_and_print_as_numbers() {
    check!().with_type::<u64>().for_each(|count| {
        let at = usize::try_from(*count).unwrap_or(usize::MAX);
        let capped = (*count).min(u64::from(u32::MAX));
        let next = capped.saturating_add(1).min(u64::from(u32::MAX));
        assert_eq!(SourceLine::from(at).to_string(), next.to_string());
        assert_eq!(SourceColumn::from(at).to_string(), next.to_string());
    });
}
