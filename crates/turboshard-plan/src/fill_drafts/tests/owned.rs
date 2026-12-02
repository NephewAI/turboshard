//! Properties of setups a pool already has.

use bolero::check;

use super::support::{PLAIN, fill_plain, pool_having, pools_of};
use crate::capability_set::{CapabilityKind, CapabilitySet};
use crate::duration::{DurationMillis, DurationSeconds};
use crate::names::CapName;
use crate::runner_pool::RunnerPool;
use crate::shard_unit::ShardUnit;

/// The units' times, the setup's seconds, its capability and a pool.
type Case = (Vec<DurationMillis>, DurationSeconds, CapName, RunnerPool);

#[test]
fn a_pool_that_has_a_setup_never_runs_or_pays_for_it() {
    check!()
        .with_type::<Case>()
        .for_each(|(times, setup, cap, pool)| {
            let kind = CapabilityKind::Setup(*setup);
            let caps = CapabilitySet {
                defined: [(cap.clone(), kind)].into(),
            };
            let needs = std::slice::from_ref(cap);
            let units: Vec<ShardUnit> = times
                .iter()
                .map(|time| ShardUnit::from_duration_and_setups(*time, needs))
                .collect();
            let has_lanes =
                pools_of(&pool_having(pool, vec![cap.clone()]), &[PLAIN]);
            let lacks_lanes =
                pools_of(&pool_having(pool, Vec::new()), &[PLAIN]);
            let with_cap = fill_plain(&units, &has_lanes, &caps);
            let without = fill_plain(&units, &lacks_lanes, &caps);
            let runs = !times.is_empty();
            let seconds = DurationMillis::from(*setup).0;
            let charge = seconds.saturating_mul(u64::from(runs));
            assert!(with_cap.iter().all(|d| d.setup.is_empty()));
            assert!(with_cap.iter().all(|d| d.setup_time.0 == 0));
            assert!(without.iter().all(|d| d.setup.contains(cap) == runs));
            assert!(without.iter().all(|d| d.setup_time.0 == charge));
        });
}
