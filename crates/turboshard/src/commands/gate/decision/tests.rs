//! Properties of a cancelled run's verdict.

use bolero::check;

use super::{Cancelled, NewerRun};
use crate::commands::gate::{JobCount, Outcome, Reason};

#[test]
fn a_cancelled_run_passes_exactly_when_a_newer_run_replaced_it() {
    check!()
        .with_type::<(JobCount, NewerRun)>()
        .for_each(|(jobs, newer)| {
            let verdict = Cancelled(*jobs).judge(*newer);
            let expected = match newer {
                NewerRun::Exists => (Outcome::Pass, Reason::Replaced(*jobs)),
                NewerRun::Absent => {
                    (Outcome::Fail, Reason::CancelledWithNoNewerRun(*jobs))
                }
            };
            assert_eq!((verdict.outcome, verdict.reason), expected);
        });
}
