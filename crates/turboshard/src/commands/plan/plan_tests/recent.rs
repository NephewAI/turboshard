//! Properties of the recent-plan lookup, which picks the run whose plan
//! supplies the weights.

use std::time::{Duration, Instant};

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::plan_workspaces::{
    Failure, PlanCase, PlanSetup, PlanWorkspace,
};

/// How the search for the earlier run's plan, which weighs the tasks, turns
/// out.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum EarlierPlanSearch {
    /// The newest run is the one that stored its plan.
    Newest,
    /// A newer run exists that stored no plan.
    AfterUnstored,
    /// A newer run exists whose stored plan is not a valid plan.
    AfterGarbage,
    /// No listed run stored a plan.
    NoneStored,
    /// GitHub refuses to list the runs.
    Refused,
    /// GitHub answers the listing after the lookup gave up.
    Slow,
    /// The cache answers a plan read after the lookup gave up.
    SlowCache,
    /// The run stored its plan but none of its shards ran.
    NeverRan,
}

impl EarlierPlanSearch {
    /// Serves the recent-runs listing and the stored plan under the run named
    /// `stored`.
    fn serve_recent_listing(
        self,
        case: &PlanCase,
        stored: u64,
        setup: PlanSetup,
    ) -> Result<PlanSetup, Failure> {
        match self {
            Self::Newest | Self::NeverRan => case.serve_recent(&[stored]),
            Self::AfterUnstored => case.serve_recent(&[3010, stored]),
            Self::AfterGarbage => {
                case.store_plan(3010, &"not a plan")?;
                case.serve_recent(&[3010, stored]);
            }
            Self::NoneStored => case.serve_recent(&[3010]),
            Self::Refused => {
                case.serve_recent_trouble(Duration::ZERO, 500);
            }
            Self::Slow => {
                case.serve_recent_trouble(Duration::from_millis(2500), 200);
            }
            Self::SlowCache => {
                case.serve_recent(&[3010, stored]);
                let api = case.serve_slow_cache(Duration::from_secs(5));
                return Ok(setup.with_variable("TURBO_API", &api));
            }
        }
        Ok(setup)
    }

    /// Whether the weights come from the recorded durations of the stored plan.
    const fn is_weighed(self) -> bool {
        matches!(
            self,
            Self::Newest | Self::AfterUnstored | Self::AfterGarbage
        )
    }

    /// Whether the shards of the earlier run ran.
    const fn has_run(self) -> bool {
        !matches!(self, Self::NeverRan)
    }
}

#[test]
fn the_weights_come_from_the_newest_listed_run_whose_plan_is_stored() {
    check!()
        .exhaustive()
        .with_type::<EarlierPlanSearch>()
        .for_each(|search| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let first = case.plan_with(&PlanSetup::for_run(3001))?;
            if search.has_run() {
                case.run_shards(&first.read_entries()?)?;
            }
            let setup = PlanSetup::for_run(3002);
            let setup = search.serve_recent_listing(&case, 3001, setup)?;
            case.write("packages/p0/src/index.txt", "edited\n")?;
            let started = Instant::now();
            let second = case.plan_with(&setup)?;
            let waited = started.elapsed();
            let weighed = second.weighed_from(&first, 3001);
            assert_eq!(weighed, search.is_weighed(), "{}", second.file);
            let slow = matches!(search, EarlierPlanSearch::Slow);
            assert!(
                waited >= Duration::from_millis(1500) || !slow,
                "{waited:?}"
            );
            Ok::<(), Failure>(())
        });
}
