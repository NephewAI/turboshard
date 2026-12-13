//! Property tests for setups that overlap the tasks and each other.

use std::time::Duration;

use bolero::check;

use super::helpers::packing_units::{pool_having, pools_of, to_millis};
use crate::names::CapName;
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::runners::pool::RunnerPool;
use crate::runners::profile::TaskConcurrency;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

/// Builds a time of this many seconds.
fn secs(seconds: u16) -> Duration {
    Duration::from_secs(u64::from(seconds))
}

#[test]
fn a_unit_without_a_setup_costs_only_its_share_while_the_setup_outlasts_it() {
    check!()
        .with_type::<(u16, u16, u16, TaskConcurrency, CapName, RunnerPool)>()
        .for_each(|(held, free, setup, lanes, cap, pool)| {
            let kind = CapabilityKind::Setup(secs(*setup));
            let caps = CapabilitySet {
                defined: [(cap.clone(), kind)].into(),
                ..CapabilitySet::default()
            };
            let pools = pools_of(&pool_having(pool, Vec::new()), &[*lanes]);
            let needing = ShardUnit::from_duration_and_setups(
                to_millis(*held),
                std::slice::from_ref(cap),
            );
            let plain =
                ShardUnit::from_duration_and_setups(to_millis(*free), &[]);
            let mut draft = ShardDraft::new(0, &pools[0]);
            draft.take_unit(0, &needing);
            let rate = f64::from(u8::from(*lanes));
            let share = f64::from(*held) / 1000.0 / rate;
            let work = (f64::from(*held) + f64::from(*free)) / 1000.0 / rate;
            let want = (f64::from(*setup) + share).max(work);
            let got = draft.estimate_finish_time(&plain, &caps);
            assert!((got - want).abs() < 1e-6, "{got} != {want}");
        });
}

#[test]
fn a_before_tasks_setup_holds_back_every_unit_not_only_the_ones_that_need_it() {
    check!()
        .with_type::<(u16, u16, u16, TaskConcurrency, CapName, RunnerPool)>()
        .for_each(|(held, free, setup, lanes, cap, pool)| {
            let kind = CapabilityKind::Setup(secs(*setup));
            let caps = CapabilitySet {
                defined: [(cap.clone(), kind)].into(),
                before_tasks: [cap.clone()].into(),
            };
            let pools = pools_of(&pool_having(pool, Vec::new()), &[*lanes]);
            let needing = ShardUnit::from_duration_and_setups(
                to_millis(*held),
                std::slice::from_ref(cap),
            );
            let plain =
                ShardUnit::from_duration_and_setups(to_millis(*free), &[]);
            let mut draft = ShardDraft::new(0, &pools[0]);
            draft.take_unit(0, &needing);
            let rate = f64::from(u8::from(*lanes));
            let work = (f64::from(*held) + f64::from(*free)) / 1000.0 / rate;
            let want = f64::from(*setup) + work;
            let got = draft.estimate_finish_time(&plain, &caps);
            assert!((got - want).abs() < 1e-6, "{got} != {want}");
        });
}

#[test]
fn setups_run_side_by_side_so_the_slowest_sets_the_finish() {
    check!()
        .with_type::<(u16, u16, TaskConcurrency, RunnerPool)>()
        .for_each(|(first, second, lanes, pool)| {
            let (a, b) = (CapName::from("a"), CapName::from("b"));
            let defined = [
                (a.clone(), CapabilityKind::Setup(secs(*first))),
                (b.clone(), CapabilityKind::Setup(secs(*second))),
            ];
            let caps = CapabilitySet {
                defined: defined.into(),
                ..CapabilitySet::default()
            };
            let pools = pools_of(&pool_having(pool, Vec::new()), &[*lanes]);
            let unit = |cap: &CapName| {
                ShardUnit::from_duration_and_setups(
                    Duration::ZERO,
                    std::slice::from_ref(cap),
                )
            };
            let mut draft = ShardDraft::new(0, &pools[0]);
            draft.take_unit(0, &unit(&a));
            let got = draft.estimate_finish_time(&unit(&b), &caps);
            let want = f64::from(*first.max(second));
            assert!((got - want).abs() < 1e-6, "{got} != {want}");
        });
}
