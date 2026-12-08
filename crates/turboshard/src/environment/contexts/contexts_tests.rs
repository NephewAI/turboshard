//! Properties of the run read from the `GITHUB_*` variables.

use bolero::check;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;
use turboshard_setups::RunNumber;

#[test]
fn the_runs_identity_variables_are_read_into_the_run() {
    check!()
        .with_type::<(u64, [String; 6])>()
        .for_each(|(number, text)| {
            let names = [
                "GITHUB_REPOSITORY_OWNER",
                "GITHUB_ACTOR",
                "GITHUB_TRIGGERING_ACTOR",
                "GITHUB_JOB",
                "GITHUB_WORKFLOW",
                "GITHUB_BASE_REF",
            ];
            let set = |n: &str, v: &str| (String::from(n), String::from(v));
            let pairs = names.iter().zip(text).map(|(n, v)| set(n, v));
            let number_var = set("GITHUB_RUN_NUMBER", &number.to_string());
            let run = ProcessEnvironment::from_pairs(hosted_step_variables(
                pairs.chain([number_var]),
            ))?
            .run;
            let read = [
                run.repository_owner.as_ref().map(ToString::to_string),
                run.actor.as_ref().map(ToString::to_string),
                run.triggering_actor.as_ref().map(ToString::to_string),
                run.job.as_ref().map(ToString::to_string),
                run.workflow.as_ref().map(ToString::to_string),
                run.base_ref.as_ref().map(ToString::to_string),
            ];
            assert_eq!(read, text.clone().map(Some));
            assert_eq!(run.run_number, Some(RunNumber(*number)));
            Ok::<(), EnvironmentError>(())
        });
}
