//! Properties of the setups that the plan refuses at their config position and
//! of those it accepts.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::plan_workspaces::{
    CONFIG, Failure, PlanCase, PlanFailure, PlanSetup, PlanWorkspace,
};

/// A composite action whose step reads `secrets`, which setups cannot see.
const BAD_ACTION: &str = concat!(
    "name: bad\ndescription: bad\nruns:\n  using: composite\n  steps:\n",
    "    - run: echo ${{ secrets.T }}\n      shell: bash\n"
);

/// A setup that the plan refuses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum RefusedSetup {
    /// A step with an id that reads `secrets`.
    StepWithId,
    /// A setup that is a local action that does not exist.
    MissingAction,
    /// A setup that is a local composite action that reads `secrets`.
    BadLocalAction,
}

/// A setup that the plan accepts.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TakenSetup {
    /// A step that may fail and has a timeout, written as booleans and numbers.
    Tuned,
    /// The same step, written as text.
    TunedAsText,
}

impl RefusedSetup {
    /// Builds the capabilities that the config adds.
    const fn refused_capabilities(self) -> &'static str {
        match self {
            Self::StepWithId => concat!(
                "capabilities:\n  s:\n    steps:\n      - id: boom\n",
                "        run: echo ${{ secrets.T }}\n"
            ),
            Self::MissingAction => {
                concat!(
                    "capabilities:\n  s:\n    steps:\n",
                    "      - uses: $/.github/actions/ghost\n"
                )
            }
            Self::BadLocalAction => {
                concat!(
                    "capabilities:\n  s:\n    steps:\n",
                    "      - uses: $/.github/actions/bad\n"
                )
            }
        }
    }
}

impl RefusedSetup {
    /// Gives the text of the config line that the error points at.
    const fn marker_text(self) -> &'static str {
        match self {
            Self::StepWithId => "- id: boom",
            Self::MissingAction | Self::BadLocalAction => "steps:",
        }
    }
}

impl TakenSetup {
    /// Builds the capabilities that the config adds.
    const fn taken_capabilities(self) -> &'static str {
        match self {
            Self::Tuned => concat!(
                "capabilities:\n  s:\n    steps:\n      - run: echo hi\n",
                "        continue-on-error: true\n        timeout-minutes: 5\n"
            ),
            Self::TunedAsText => concat!(
                "capabilities:\n  s:\n    steps:\n      - run: echo hi\n",
                "        continue-on-error: 'true'\n",
                "        timeout-minutes: '5'\n"
            ),
        }
    }
}

#[test]
fn a_refused_setup_fails_at_its_place_in_the_config() {
    check!()
        .exhaustive()
        .with_type::<RefusedSetup>()
        .for_each(|refused| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            if let RefusedSetup::BadLocalAction = refused {
                case.write(".github/actions/bad/action.yml", BAD_ACTION)?;
            }
            let config = format!("{CONFIG}{}", refused.refused_capabilities());
            case.write(".github/turboshard.yml", &config)?;
            let failure = case.attempt_plan(&PlanSetup::for_run(1))?.err();
            let at = failure.as_ref().and_then(PlanFailure::find_failure_place);
            let line = config
                .lines()
                .position(|text| text.contains(refused.marker_text()))
                .and_then(|index| u32::try_from(index.saturating_add(1)).ok());
            assert_eq!(
                at.map(|place| place.line.map(|line| line.0)),
                Some(line)
            );
            Ok::<(), Failure>(())
        });
}

#[test]
fn a_setup_with_a_timeout_and_a_may_fail_flag_is_planned_either_way() {
    check!()
        .exhaustive()
        .with_type::<TakenSetup>()
        .for_each(|taken| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let config = format!("{CONFIG}{}", taken.taken_capabilities());
            case.write(".github/turboshard.yml", &config)?;
            let outcome = case.plan_with(&PlanSetup::for_run(1))?;
            assert_eq!(outcome.output_text("tasks")?, "2");
            Ok::<(), Failure>(())
        });
}
