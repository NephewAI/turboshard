//! What the environment can break or degrade in a plan.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{Case, Failure, Outcome, Setup, Workspace};
use crate::commands::PlanFailure;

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
    /// `.turboshard` is a file, so plan.json isn't written.
    NoDirectory,
    /// The runner's temp holds a turbo.json that isn't JSON.
    BadTemp,
}

impl BrokenEnvironment {
    /// How the plan fails in `case`.
    fn check_failure_for_case(
        self,
        case: &Case,
    ) -> Result<Option<PlanFailure>, Failure> {
        let setup = Setup::run(1);
        match self {
            Self::RelativeWorkspace => {
                let setup = setup.var("GITHUB_WORKSPACE", "relative/checkout");
                Ok(case.attempt(&setup)?.err())
            }
            Self::Outputs => Ok(case.plan_unwritable(&setup)?.err()),
        }
    }
}

impl DegradedEnvironment {
    /// The plan in `case`, which succeeds.
    fn run_plan_for_case(self, case: &Case) -> Result<Outcome, Failure> {
        let setup = Setup::run(1);
        match self {
            Self::NoDirectory => {
                case.write(".turboshard", "not a directory")?;
                Ok(case.attempt_unfiled(&setup)??)
            }
            Self::BadTemp => {
                case.write_temp("turbo.json", "{")?;
                case.plan(&setup)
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
            let case = Case::open(&Workspace::single())?;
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
            let case = Case::open(&Workspace::single())?;
            assert_eq!(
                degraded.run_plan_for_case(&case)?.output("tasks")?,
                "2"
            );
            Ok::<(), Failure>(())
        });
}
