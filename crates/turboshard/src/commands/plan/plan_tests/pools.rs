//! Which pools a plan uses: the profile, the shard count and `max` choose them.

use super::helpers::plan_workspaces::{CHAIN, PlanCase, PlanSetup};

const POOLS: &str = "\
tasks: [build, test]
max: 1
pools:
  small: { runs-on: ubuntu-latest, priority: 10 }
  big: { runs-on: ubuntu-latest, priority: 100 }
  unused: { runs-on: ubuntu-latest, priority: 1000 }
profiles:
  default: [small]
  wide: [small, big]
";

#[test]
fn the_wide_profile_with_two_shards_uses_big_and_never_an_unlisted_pool() {
    let case = PlanCase::open(&CHAIN);
    case.write(".github/turboshard.yml", POOLS);
    let setup = PlanSetup::for_run(1)
        .with_input("profile", "wide")
        .with_input("max", "2")
        .with_input("shards", "2");
    let entries = case.plan(&setup).entries();
    assert_eq!(entries.len(), 2);
    let pools: Vec<_> = entries.iter().map(|e| e.pool.to_string()).collect();
    assert!(!pools.contains(&"unused".to_owned()));
    assert!(pools.contains(&"big".to_owned()));
}
