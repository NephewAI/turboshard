//! Fixed fleets: the free runners GitHub says each has, with each pool's token.

mod kinds;

use std::time::{Duration, Instant};

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use serde_json::Value;

use self::kinds::{FleetCredential, FleetReply, TestFleet};
use super::support::{
    CaseBudget, Failure, FleetPlace, PlanCase, PlanSetup, PlanWorkspace,
    RUN_TOKEN,
};

/// How many workspaces the property runs.
static FLEETS: CaseBudget = CaseBudget::with_some_cases();

/// The config before the fleets: an unlimited pool.
const HEAD: &str = concat!(
    "version: 1\nturbo: { tasks: [build, test] }\n",
    "pools:\n  box: { runs-on: ubuntu-latest }\n",
);

/// The fleets of a profile and what the run's token sees.
#[derive(Debug, Clone, TypeGenerator)]
struct FleetScenario {
    /// What the run's token sees.
    run: FleetReply,
    /// The fixed fleets.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    fleets: Vec<TestFleet>,
}

impl FleetScenario {
    /// The config: an unlimited pool and each fleet.
    fn scenario_config(&self) -> String {
        let pools = self.fleets.iter().enumerate();
        let pools: String =
            pools.map(|(at, each)| each.fleet_config(at)).collect();
        format!("{HEAD}{pools}")
    }

    /// The fleets with a token of their own.
    fn list_owning_fleets(&self) -> impl Iterator<Item = (usize, &TestFleet)> {
        let fleets = self.fleets.iter().enumerate();
        fleets.filter(|(_, each)| each.credential == FleetCredential::Own)
    }

    /// The plan that probes the fleets.
    fn scenario_setup(&self) -> PlanSetup {
        let setup = PlanSetup::for_run(5001);
        self.list_owning_fleets().fold(setup, |setup, (at, _)| {
            setup.with_variable(
                &format!("POOL_TOKEN_{at}"),
                &format!("tok-{at}"),
            )
        })
    }

    /// Serves what each token sees.
    fn serve_fleets_into_case(&self, case: &PlanCase) {
        for place in [FleetPlace::Repository, FleetPlace::Group] {
            case.serve_fleet(place, RUN_TOKEN, &self.run.to_served());
        }
        self.list_owning_fleets().for_each(|(at, fleet)| {
            let token = format!("tok-{at}");
            case.serve_fleet(fleet.place, &token, &fleet.reply.to_served());
        });
    }

    /// The free runners plan.json holds for pool `index`.
    fn build_expected_value(&self, index: usize) -> Value {
        let fleet = self.fleets.get(index);
        Value::from(
            fleet.map(|f| {
                f.find_heard_reply(&self.run).count_free_slots(f.reserve)
            }),
        )
    }

    /// Checks the plan waited for a slow fleet and holds each free count.
    fn assert_plan_holds(&self, file: &Value, waited: Duration) {
        let slow = self.fleets.iter().any(|each| {
            matches!(each.find_heard_reply(&self.run), FleetReply::Slow)
        });
        assert!(waited >= Duration::from_millis(700) || !slow, "{waited:?}");
        let pools = file.pointer("/pools");
        let pools = pools.and_then(Value::as_array).into_iter().flatten();
        let fleets: Vec<_> = pools
            .filter_map(|pool| {
                let name = pool.get("name")?.as_str()?;
                Some((name.strip_prefix('f')?.parse::<usize>().ok()?, pool))
            })
            .collect();
        assert_eq!(fleets.len(), self.fleets.len());
        for (index, pool) in fleets {
            assert_eq!(
                pool.get("free"),
                Some(&self.build_expected_value(index))
            );
        }
    }
}

#[test]
fn a_fleet_counts_its_idle_labelled_runners_as_its_token_sees_them() {
    check!().with_type::<FleetScenario>().for_each(|scenario| {
        if !FLEETS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
        case.write(".github/turboshard.yml", &scenario.scenario_config())?;
        scenario.serve_fleets_into_case(&case);
        let started = Instant::now();
        let outcome = case.plan_with(&scenario.scenario_setup())?;
        scenario.assert_plan_holds(&outcome.file, started.elapsed());
        Ok::<(), Failure>(())
    });
}
