//! Fixed fleets: the free runners GitHub says each has, with each pool's token.

mod kinds;

use crate::tests::support::CaseCount;
use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use serde_json::Value;

use self::kinds::{Credential, Fleet, Reply};
use super::support::{
    Case, CaseBudget, Failure, Json, RUN_TOKEN, Setup, Where, Workspace,
};

/// How many workspaces the property runs.
static FLEETS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// The config before the fleets: an unlimited pool.
const HEAD: &str = concat!(
    "version: 1\nturbo: { tasks: [build, test] }\n",
    "pools:\n  box: { runs-on: ubuntu-latest }\n",
);

/// The fleets of a profile and what the run's token sees.
#[derive(Debug, Clone, TypeGenerator)]
struct Scenario {
    /// What the run's token sees.
    run: Reply,
    /// The fixed fleets.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    fleets: Vec<Fleet>,
}

impl Scenario {
    /// The config: an unlimited pool and each fleet.
    fn config(&self) -> String {
        let pools = self.fleets.iter().enumerate();
        let pools: String = pools.map(|(at, each)| each.config(at)).collect();
        format!("{HEAD}{pools}")
    }

    /// The fleets with a token of their own.
    fn owning(&self) -> impl Iterator<Item = (usize, &Fleet)> {
        let fleets = self.fleets.iter().enumerate();
        fleets.filter(|(_, each)| each.credential == Credential::Own)
    }

    /// The plan that probes the fleets.
    fn setup(&self) -> Setup {
        let setup = Setup::run(5001);
        self.owning().fold(setup, |setup, (at, _)| {
            setup.var(&format!("POOL_TOKEN_{at}"), &format!("tok-{at}"))
        })
    }

    /// Serves what each token sees.
    fn serve(&self, case: &Case) {
        for place in [Where::Repository, Where::Group] {
            case.serve_fleet(place, RUN_TOKEN, &self.run.served());
        }
        for (at, fleet) in self.owning() {
            let token = format!("tok-{at}");
            case.serve_fleet(fleet.place, &token, &fleet.reply.served());
        }
    }

    /// The free runners plan.json holds for pool `index`.
    fn expected(&self, index: usize) -> Value {
        let fleet = self.fleets.get(index);
        Value::from(fleet.map(|f| f.heard(&self.run).free(f.reserve)))
    }

    /// Checks plan.json holds each fleet's free runners.
    fn holds(&self, file: &Value) {
        let slow = self
            .fleets
            .iter()
            .any(|each| matches!(each.heard(&self.run), Reply::Slow));
        let waited = Json::at(file, &["timings_ms", "probes"]);
        let waited = waited.and_then(Value::as_u64).unwrap_or(0);
        assert!(waited >= 700 || !slow, "{waited}");
        let pools = Json::at(file, &["pools"]);
        let pools = pools.and_then(Value::as_array).into_iter().flatten();
        let fleets: Vec<_> = pools
            .filter_map(|pool| {
                let name = Json::text(pool, &["name"])?;
                Some((name.strip_prefix('f')?.parse::<usize>().ok()?, pool))
            })
            .collect();
        assert_eq!(fleets.len(), self.fleets.len());
        for (index, pool) in fleets {
            assert_eq!(pool.get("free"), Some(&self.expected(index)));
        }
    }
}

#[test]
fn a_fleet_counts_its_idle_labelled_runners_as_its_token_sees_them() {
    check!().with_type::<Scenario>().for_each(|scenario| {
        if !FLEETS.spend_case() {
            return Ok(());
        }
        let case = Case::open(&Workspace::single())?;
        case.write(".github/turboshard.yml", &scenario.config())?;
        scenario.serve(&case);
        let outcome = case.plan(&scenario.setup())?;
        scenario.holds(&outcome.file);
        Ok::<(), Failure>(())
    });
}
