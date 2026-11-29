//! `select: affected`: the tasks of what changed since the base.

use crate::tests::support::CaseCount;
use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CONFIG, Case, CaseBudget, Failure, Setup, Workspace};

/// How many workspaces the property runs.
static AFFECTED: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);

/// The tasks a plan may hold, and the ones it must.
#[derive(Debug, Default)]
struct AffectedExpectation {
    /// Every task the plan may hold.
    bound: BTreeSet<String>,
    /// The tasks it must hold.
    edited: BTreeSet<String>,
}

/// Where the base to diff against comes from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum AffectedBase {
    /// The config's `select.base`.
    Config,
    /// The base of the event's pull request, which is the head itself.
    Event,
}

impl AffectedBase {
    /// The config, and the event file when the event gives the base.
    fn affected_config(self) -> String {
        let named = match self {
            Self::Config => "  base: HEAD~1\n",
            Self::Event => "",
        };
        format!("{CONFIG}select:\n  run: affected\n{named}")
    }

    /// The plan, with the event's path when the event gives the base.
    fn build_setup_for_case(self, case: &Case) -> Result<Setup, Failure> {
        let setup = Setup::run(1);
        let Self::Event = self else {
            return Ok(setup);
        };
        let event = r#"{"pull_request":{"base":{"sha":"HEAD"}}}"#;
        let path = case.write_temp("event.json", event)?;
        Ok(setup.var("GITHUB_EVENT_PATH", &path.display().to_string()))
    }

    /// The tasks a plan from this base may hold, and those it must.
    fn build_expected_affected(
        self,
        case: &Case,
        workspace: &Workspace,
        last: usize,
    ) -> AffectedExpectation {
        let of = |package: usize| format!("c{}-p{package}#", case.id);
        let related: Vec<_> = workspace.reach(last).into_iter().collect();
        let related: Vec<String> =
            related.into_iter().chain([last]).map(of).collect();
        let scripted = workspace.scripted(case.id);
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
        workspace: &Workspace,
    ) -> Result<(), Failure> {
        let case = Case::open(workspace)?;
        case.write(".github/turboshard.yml", &self.affected_config())?;
        let last = workspace.count().saturating_sub(1);
        case.write(&format!("packages/p{last}/src/index.txt"), "edited\n")?;
        let planned = case.plan(&self.build_setup_for_case(&case)?)?.planned();
        let AffectedExpectation { bound, edited } =
            self.build_expected_affected(&case, workspace, last);
        assert!(edited.is_subset(&planned), "{planned:?}");
        assert!(planned.is_subset(&bound), "{planned:?}");
        Ok(())
    }
}

#[test]
fn an_affected_plan_holds_only_the_tasks_of_what_changed_since_the_base() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !AFFECTED.spend_case() {
            return Ok(());
        }
        [AffectedBase::Config, AffectedBase::Event]
            .into_iter()
            .try_for_each(|base| base.assert_affected_holds(workspace))?;
        Ok::<(), Failure>(())
    });
}
