//! Properties of fixed fleets: the free runners that GitHub reports for each
//! fleet and its token.

pub(crate) mod helpers;

use std::time::{Duration, Instant};

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use serde_json::Value;

use self::helpers::kinds::{FleetCredential, FleetReply, TestFleet};
use super::helpers::plan_workspaces::{
    Failure, FleetPlace, PlanCase, PlanSetup, PlanWorkspace, RUN_TOKEN,
};

/// The config before the fleets are added, which holds one unlimited pool.
const HEAD: &str = concat!(
    "tasks: [build, test]\n",
    "pools:\n  box: { runs-on: ubuntu-latest }\n",
);

/// The fleets of a profile and the runners that the run's token sees.
#[derive(Debug, Clone, TypeGenerator)]
struct FleetScenario {
    /// The runners that the run's own token sees.
    run: FleetReply,
    /// The fixed fleets of the profile.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    fleets: Vec<TestFleet>,
}

impl FleetScenario {
    /// Builds the config with an unlimited pool and each fleet.
    fn scenario_config(&self) -> String {
        let pools = self.fleets.iter().enumerate();
        let pools: String =
            pools.map(|(at, each)| each.fleet_config(at)).collect();
        format!("{HEAD}{pools}")
    }

    /// Lists the fleets that have a token of their own.
    fn list_owning_fleets(&self) -> impl Iterator<Item = (usize, &TestFleet)> {
        let fleets = self.fleets.iter().enumerate();
        fleets.filter(|(_, each)| each.credential == FleetCredential::Own)
    }

    /// Builds the plan that probes the fleets.
    fn scenario_setup(&self) -> PlanSetup {
        let setup = PlanSetup::for_run(5001);
        self.list_owning_fleets().fold(setup, |setup, (at, _)| {
            setup.with_variable(
                &format!("POOL_TOKEN_{at}"),
                &format!("tok-{at}"),
            )
        })
    }

    /// Serves the runners that each token sees.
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

    /// Checks that the plan waited for a slow fleet and holds the free count of
    /// each fleet.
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
    check!()
        .with_type::<FleetScenario>()
        .with_iterations(12)
        .for_each(|scenario| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            case.write(".github/turboshard.yml", &scenario.scenario_config())?;
            scenario.serve_fleets_into_case(&case);
            let started = Instant::now();
            let outcome = case.plan_with(&scenario.scenario_setup())?;
            scenario.assert_plan_holds(&outcome.file, started.elapsed());
            Ok::<(), Failure>(())
        });
}
