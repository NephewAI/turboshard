//! Property tests for the summary's counts.

use bolero::check;

use super::*;

#[test]
fn a_count_prints_as_its_decimal_number() {
    check!().with_type::<u32>().for_each(|count| {
        assert_eq!(ReportCount(*count).to_string(), count.to_string());
    });
}
