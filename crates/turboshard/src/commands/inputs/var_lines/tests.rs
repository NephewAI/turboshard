//! Properties of the line numbers that a `vars` error names.

use bolero::check;

use super::LineNumber;

#[test]
fn a_line_number_prints_as_its_decimal_number() {
    check!().with_type::<usize>().for_each(|line| {
        assert_eq!(LineNumber(*line).to_string(), line.to_string());
    });
}
