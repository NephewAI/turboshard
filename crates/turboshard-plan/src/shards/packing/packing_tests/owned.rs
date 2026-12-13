//! Property tests for setups a pool already has.

use std::time::Duration;

use bolero::check;

use super::helpers::packing_units::{
    PLAIN, fill_plain, pool_having, pools_of, to_millis,
};
use crate::names::CapName;
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::runners::pool::RunnerPool;
use crate::shards::unit::ShardUnit;

/// The units' times, the setup's seconds, its capability and a pool.
type Case = (Vec<u16>, u16, CapName, RunnerPool);

#[test]
fn a_pool_that_has_a_setup_never_runs_or_pays_for_it() {
    check!()
        .with_type::<Case>()
        .for_each(|(times, setup, cap, pool)| {
            let kind =
                CapabilityKind::Setup(Duration::from_secs(u64::from(*setup)));
            let caps = CapabilitySet {
                defined: [(cap.clone(), kind)].into(),
                ..CapabilitySet::default()
            };
            let needs = std::slice::from_ref(cap);
            let units: Vec<ShardUnit> = times
                .iter()
                .map(|time| {
                    ShardUnit::from_duration_and_setups(to_millis(*time), needs)
                })
                .collect();
            let has = pools_of(&pool_having(pool, vec![cap.clone()]), &[PLAIN]);
            let lacks = pools_of(&pool_having(pool, Vec::new()), &[PLAIN]);
            let with_cap = fill_plain(&units, &has, &caps);
            let without = fill_plain(&units, &lacks, &caps);
            let runs = !times.is_empty();
            let waiting: u64 = times.iter().map(|time| u64::from(*time)).sum();
            let held = Duration::from_millis(waiting);
            assert!(with_cap.iter().all(|d| d.setup_load.is_empty()));
            assert!(without.iter().all(|d| d.setup.contains(cap) == runs));
            let loads = without.iter().map(|d| d.setup_load.get(cap));
            assert!(loads.into_iter().all(|l| l.is_none_or(|l| *l == held)));
        });
}
