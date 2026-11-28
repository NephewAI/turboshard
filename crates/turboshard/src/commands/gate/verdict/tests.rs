//! Properties of announcing a verdict.

use bolero::check;

use super::{Outcome, Verdict};
use crate::commands::tests::support::annotated::Annotated;

#[test]
fn a_pass_is_one_notice_and_a_fail_one_error_each_naming_the_gate() {
    check!().with_type::<Verdict>().for_each(|verdict| {
        let text = Annotated::by(|| verdict.announce());
        let start = match verdict.outcome {
            Outcome::Pass => "::notice title=Gate passed::",
            Outcome::Fail => "::error title=Gate failed::",
        };
        assert!(text.starts_with(start), "{text:?}");
        assert_eq!(text.matches('\n').count(), 1, "{text:?}");
    });
}
