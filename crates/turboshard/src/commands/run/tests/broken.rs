//! `command: run` when it can't finish: the exit each way takes.

use bolero::check;

use super::support::{Broken, CaseError, Check, GeneratedRepo, Scenarios};

#[test]
fn a_run_that_cant_finish_fails_with_the_exit_of_what_broke() {
    check!()
        .exhaustive()
        .with_type::<Broken>()
        .for_each(|broken| {
            let repo = GeneratedRepo::one(Check::Pass);
            Scenarios(&repo).broken(*broken)?;
            Ok::<(), CaseError>(())
        });
}
