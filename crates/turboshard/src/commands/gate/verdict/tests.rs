//! Properties of concluding a verdict.

use bolero::check;

use super::{Outcome, Verdict};
use crate::commands::tests::support::annotated::Annotated;

#[test]
fn a_pass_is_one_notice_and_a_fail_an_error_carrying_its_reason() {
    check!().with_type::<Verdict>().for_each(|verdict| {
        let text = Annotated::by(|| {
            let concluded = verdict.clone().conclude();
            let failed = concluded.err().map(|error| error.to_string());
            assert_eq!(
                failed,
                (verdict.outcome == Outcome::Fail)
                    .then(|| format!("the gate failed: {}", verdict.reason))
            );
        });
        match verdict.outcome {
            Outcome::Pass => {
                assert!(text.starts_with("::notice title=Gate passed::"));
                assert_eq!(text.matches('\n').count(), 1, "{text:?}");
            }
            Outcome::Fail => assert!(text.is_empty(), "{text:?}"),
        }
    });
}
