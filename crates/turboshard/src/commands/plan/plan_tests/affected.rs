//! Properties of `select: affected`, which plans the tasks of packages changed
//! since the base.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::plan_workspaces::{
    CONFIG, Failure, PlanCase, PlanSetup, PlanWorkspace,
};

/// The tasks that a plan may hold and the tasks that it must hold.
#[derive(Debug, Default)]
struct AffectedExpectation {
    /// Every task that the plan may hold.
    bound: BTreeSet<String>,
    /// The tasks that the plan must hold.
    edited: BTreeSet<String>,
}

/// The source of the base commit that the plan diffs against.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum AffectedBase {
    /// The base commit that the config sets in `select.base`.
    Config,
    /// The base commit of the event's pull request, which here is the head
    /// commit itself.
    Event,
}

impl AffectedBase {
    /// Builds the config, and the event file when the event gives the base.
    fn affected_config(self) -> String {
        let named = match self {
            Self::Config => "  base: HEAD~1\n",
            Self::Event => "",
        };
        format!("{CONFIG}select:\n  run: affected\n{named}")
    }

    /// Builds the plan, with the event file path when the event gives the base.
    fn build_setup_for_case(
        self,
        case: &PlanCase,
    ) -> Result<PlanSetup, Failure> {
        let setup = PlanSetup::for_run(1);
        let Self::Event = self else {
            return Ok(setup);
        };
        let event = r#"{"pull_request":{"base":{"sha":"HEAD"}}}"#;
        let path = case.write_temp("event.json", event)?;
        Ok(setup
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string()))
    }

    /// Gives the tasks that a plan from this base may hold and those it must
    /// hold.
    fn build_expected_affected(
        self,
        case: &PlanCase,
        workspace: &PlanWorkspace,
        last: usize,
    ) -> AffectedExpectation {
        let of = |package: usize| format!("c{}-p{package}#", case.id);
        let related: Vec<_> = workspace.reach_from(last).into_iter().collect();
        let related: Vec<String> =
            related.into_iter().chain([last]).map(of).collect();
        let scripted = workspace.scripted_tasks(case.id);
        let near: BTreeSet<_> = scripted
            .into_iter()
            .filter(|id| related.iter().any(|own| id.starts_with(own)))
            .collect();
        let edited = near
            .iter()
            .filter(|id| id.starts_with(&of(last)))
            .cloned()
            .collect();
        match self {
            Self::Config => AffectedExpectation {
                bound: near,
                edited,
            },
            Self::Event => AffectedExpectation::default(),
        }
    }

    /// Plans in a case from this base after the last package changed.
    fn assert_affected_holds(
        self,
        workspace: &PlanWorkspace,
    ) -> Result<(), Failure> {
        let case = PlanCase::open_case(workspace)?;
        case.write(".github/turboshard.yml", &self.affected_config())?;
        let last = workspace.count_packages().saturating_sub(1);
        case.write(&format!("packages/p{last}/src/index.txt"), "edited\n")?;
        let planned = case
            .plan_with(&self.build_setup_for_case(&case)?)?
            .planned_task_ids();
        let AffectedExpectation { bound, edited } =
            self.build_expected_affected(&case, workspace, last);
        assert!(edited.is_subset(&planned), "{planned:?}");
        assert!(planned.is_subset(&bound), "{planned:?}");
        Ok(())
    }
}

#[test]
fn an_affected_plan_holds_only_the_tasks_of_what_changed_since_the_base() {
    check!()
        .with_type::<PlanWorkspace>()
        .with_iterations(3)
        .for_each(|workspace| {
            [AffectedBase::Config, AffectedBase::Event]
                .into_iter()
                .try_for_each(|base| base.assert_affected_holds(workspace))?;
            Ok::<(), Failure>(())
        });
}
