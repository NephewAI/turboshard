//! The properties of scanning texts and conditions that are not valid
//! expressions.

use bolero::check;

use super::StepScan;
use crate::InvalidSetupError;

#[test]
fn a_text_without_an_expression_scans_clean() {
    check!().with_type::<String>().for_each(|text| {
        let mut scan = StepScan::default();
        scan.scan_text(&text.replace('$', ""));
        assert!(scan.problems.is_empty() && scan.reads.is_empty());
    });
}

#[test]
fn any_text_scans_and_is_unclosed_exactly_when_an_expression_never_ends() {
    check!().with_type::<String>().for_each(|text| {
        let mut scan = StepScan::default();
        scan.scan_text(text);
        StepScan::default().scan_condition(text);
        let unclosed = scan
            .problems
            .iter()
            .any(|p| matches!(p, InvalidSetupError::ExprUnclosed { .. }));
        let split = crate::expr::TemplatePiece::split_template(text);
        assert_eq!(unclosed, split.is_err(), "{text:?}");
    });
}
