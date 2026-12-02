//! The recent-plan lookup: which listed run's plan the weights come from.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use serde_json::Value;

use super::support::{Case, Failure, Setup, Workspace};

/// How the search for the earlier run's plan that weighs the tasks turns out.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum EarlierPlanSearch {
    /// The run that stored its plan is the newest.
    Newest,
    /// A run that stored no plan is newer.
    AfterUnstored,
    /// A run whose stored plan isn't a plan is newer.
    AfterGarbage,
    /// No listed run stored a plan.
    NoneStored,
    /// GitHub refuses the listing.
    Refused,
    /// GitHub answers the listing after the lookup gave up.
    Slow,
    /// The cache answers a plan read after the lookup gave up.
    SlowCache,
    /// The run stored its plan but none of its shards ran.
    NeverRan,
}

impl EarlierPlanSearch {
    /// Serves the recent-runs listing, the stored plan under run `stored`.
    fn serve_recent_listing(
        self,
        case: &Case,
        stored: u64,
        setup: Setup,
    ) -> Result<Setup, Failure> {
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
                return Ok(setup.var("TURBO_API", &api));
            }
        }
        Ok(setup)
    }

    /// Whether the weights come from the stored plan's recorded durations.
    const fn is_weighed(self) -> bool {
        matches!(
            self,
            Self::Newest | Self::AfterUnstored | Self::AfterGarbage
        )
    }

    /// Whether the earlier run's shards ran.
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
            let case = Case::open(&Workspace::single())?;
            let first = case.plan(&Setup::run(3001))?;
            if search.has_run() {
                case.run_shards(&first.entries()?)?;
            }
            let setup = Setup::run(3002);
            let setup = search.serve_recent_listing(&case, 3001, setup)?;
            case.write("packages/p0/src/index.txt", "edited\n")?;
            let second = case.plan(&setup)?;
            let weighed = second.weighed_from(&first, 3001);
            assert_eq!(weighed, search.is_weighed(), "{}", second.file);
            let waited = second.file.pointer("/timings_ms/recent_plan");
            let waited = waited.and_then(Value::as_u64).unwrap_or(0);
            assert!(
                waited >= 1500 || !matches!(search, EarlierPlanSearch::Slow),
                "{waited}"
            );
            Ok::<(), Failure>(())
        });
}
