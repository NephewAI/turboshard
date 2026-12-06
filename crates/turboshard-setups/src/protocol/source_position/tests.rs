use bolero::check;

use super::{SourceColumn, SourceLine};

#[test]
fn a_line_and_a_column_count_from_one_and_print_as_numbers() {
    check!().with_type::<u32>().for_each(|count| {
        let at = usize::try_from(*count).unwrap_or(usize::MAX);
        let next = u64::from(*count).saturating_add(1).to_string();
        assert_eq!(SourceLine::from(at).to_string(), next);
        assert_eq!(SourceColumn::from(at).to_string(), next);
    });
}

#[test]
fn a_count_past_the_end_of_the_numbers_saturates() {
    check!().with_type::<u8>().for_each(|extra| {
        let past = usize::try_from(u32::MAX)
            .unwrap_or(usize::MAX)
            .saturating_add(usize::from(*extra));
        assert_eq!(SourceLine::from(past), SourceLine(u32::MAX));
        assert_eq!(SourceColumn::from(past), SourceColumn(u32::MAX));
    });
}
