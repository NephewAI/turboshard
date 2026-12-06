//! What the environment can break or degrade in a plan.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{
    Failure, PlanCase, PlanOutcome, PlanSetup, PlanWorkspace,
};
use crate::commands::PlanCommandError;

/// A way the environment makes the plan fail.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum BrokenEnvironment {
    /// The checkout's path is relative.
    RelativeWorkspace,
    /// The runner's files refuse every write.
    Outputs,
}

/// A way the environment degrades the plan, which still succeeds.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum DegradedEnvironment {
    /// The runner's temp holds a turbo.json that isn't JSON.
    BadTemp,
}

impl BrokenEnvironment {
    /// How the plan fails in `case`.
    fn check_failure_for_case(
        self,
        case: &PlanCase,
    ) -> Result<Option<PlanCommandError>, Failure> {
        let setup = PlanSetup::for_run(1);
        match self {
            Self::RelativeWorkspace => {
                let setup = setup
                    .with_variable("GITHUB_WORKSPACE", "relative/checkout");
                Ok(case.attempt_plan(&setup)?.err())
            }
            Self::Outputs => Ok(case.plan_unwritable(&setup)?.err()),
        }
    }
}

impl DegradedEnvironment {
    /// The plan in `case`, which succeeds.
    fn run_plan_for_case(
        self,
        case: &PlanCase,
    ) -> Result<PlanOutcome, Failure> {
        let setup = PlanSetup::for_run(1);
        match self {
            Self::BadTemp => {
                case.write_temp("turbo.json", "{")?;
                case.plan_with(&setup)
            }
        }
    }
}

#[test]
fn a_broken_environment_fails_the_plan() {
    check!()
        .exhaustive()
        .with_type::<BrokenEnvironment>()
        .for_each(|broken| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let failure = broken.check_failure_for_case(&case)?;
            assert!(failure.is_some());
            Ok::<(), Failure>(())
        });
}

#[test]
fn a_degraded_environment_still_plans_every_task() {
    check!()
        .exhaustive()
        .with_type::<DegradedEnvironment>()
        .for_each(|degraded| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            assert_eq!(
                degraded.run_plan_for_case(&case)?.output_text("tasks")?,
                "2"
            );
            Ok::<(), Failure>(())
        });
}
