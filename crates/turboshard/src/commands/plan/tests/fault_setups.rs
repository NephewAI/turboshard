//! Setups the plan refuses, placed in the config, and ones it takes.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CONFIG, Case, Failure, Setup, Workspace};
use crate::exit::{Classified, Exit};

/// A composite action whose step reads `secrets`.
const BAD_ACTION: &str = concat!(
    "name: bad\ndescription: bad\nruns:\n  using: composite\n  steps:\n",
    "    - run: echo ${{ secrets.T }}\n      shell: bash\n"
);

/// A setup the plan refuses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Refused {
    /// A step with an id that reads `secrets`.
    StepWithId,
    /// A setup that is a local action that isn't there.
    MissingAction,
    /// A setup that is a local composite action that reads `secrets`.
    BadLocalAction,
}

/// A setup the plan takes.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Taken {
    /// A step that may fail and has a timeout, as booleans and numbers.
    Tuned,
    /// The same, as text.
    TunedAsText,
}

impl Refused {
    /// The capabilities the config adds.
    const fn capabilities(self) -> &'static str {
        match self {
            Self::StepWithId => concat!(
                "capabilities:\n  s:\n    steps:\n      - id: boom\n",
                "        run: echo ${{ secrets.T }}\n"
            ),
            Self::MissingAction => {
                "capabilities:\n  s:\n    setup: $/.github/actions/ghost\n"
            }
            Self::BadLocalAction => {
                "capabilities:\n  s:\n    setup: $/.github/actions/bad\n"
            }
        }
    }
}

impl Refused {
    /// The text of the config line the error points at.
    const fn marker(self) -> &'static str {
        match self {
            Self::StepWithId => "- id: boom",
            Self::MissingAction | Self::BadLocalAction => "setup:",
        }
    }
}

impl Taken {
    /// The capabilities the config adds.
    const fn capabilities(self) -> &'static str {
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
fn a_refused_setup_exits_as_config_at_its_place_in_the_config() {
    check!()
        .exhaustive()
        .with_type::<Refused>()
        .for_each(|refused| {
            let case = Case::open(&Workspace::single())?;
            if let Refused::BadLocalAction = refused {
                case.write(".github/actions/bad/action.yml", BAD_ACTION)?;
            }
            let config = format!("{CONFIG}{}", refused.capabilities());
            case.write(".github/turboshard.yml", &config)?;
            let failure = case.attempt(&Setup::run(1)).err();
            let exit = failure.as_ref().map(Classified::exit);
            assert_eq!(exit, Some(Exit::Config), "{failure:?}");
            let at = failure.as_ref().and_then(Classified::location);
            let line = config
                .lines()
                .position(|text| text.contains(refused.marker()))
                .and_then(|index| u32::try_from(index.saturating_add(1)).ok());
            assert_eq!(at.map(|place| Some(place.line.0)), Some(line));
            Ok::<(), Failure>(())
        });
}

#[test]
fn a_setup_with_a_timeout_and_a_may_fail_flag_is_planned_either_way() {
    check!()
        .exhaustive()
        .with_type::<Taken>()
        .for_each(|taken| {
            let case = Case::open(&Workspace::single())?;
            let config = format!("{CONFIG}{}", taken.capabilities());
            case.write(".github/turboshard.yml", &config)?;
            let outcome = case.plan(&Setup::run(1))?;
            assert_eq!(outcome.output("tasks")?, "2");
            Ok::<(), Failure>(())
        });
}
