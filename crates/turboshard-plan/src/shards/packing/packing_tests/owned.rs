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
            };
            let needs = std::slice::from_ref(cap);
            let units: Vec<ShardUnit> = times
                .iter()
                .map(|time| {
                    ShardUnit::from_duration_and_setups(to_millis(*time), needs)
                })
                .collect();
            let has_lanes =
                pools_of(&pool_having(pool, vec![cap.clone()]), &[PLAIN]);
            let lacks_lanes =
                pools_of(&pool_having(pool, Vec::new()), &[PLAIN]);
            let with_cap = fill_plain(&units, &has_lanes, &caps);
            let without = fill_plain(&units, &lacks_lanes, &caps);
            let runs = !times.is_empty();
            let millis = u64::from(*setup).saturating_mul(1000);
            let charge =
                Duration::from_millis(millis.saturating_mul(u64::from(runs)));
            assert!(with_cap.iter().all(|d| d.setup.is_empty()));
            assert!(with_cap.iter().all(|d| d.setup_time.is_zero()));
            assert!(without.iter().all(|d| d.setup.contains(cap) == runs));
            assert!(without.iter().all(|d| d.setup_time == charge));
        });
}
