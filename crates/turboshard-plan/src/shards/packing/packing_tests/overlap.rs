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

/// The inputs of a setup that tagged tasks hold back.
#[derive(Debug, Clone, bolero_generator::TypeGenerator)]
struct DelayCase {
    /// The seconds of the unit that needs the setup.
    held: u16,
    /// The seconds of the unit whose tasks hold the setup back.
    tagged: u16,
    /// The seconds of a unit that does neither.
    free: u16,
    /// The seconds that the setup takes.
    setup: u16,
    /// The tasks that the runner runs at once.
    lanes: TaskConcurrency,
    /// The capability that the setup provides.
    cap: CapName,
    /// The pool that the runner belongs to.
    pool: RunnerPool,
}

impl DelayCase {
    /// Gives the capabilities with the case's setup.
    fn capabilities(&self) -> CapabilitySet {
        let kind = CapabilityKind::Setup(secs(self.setup));
        CapabilitySet {
            defined: [(self.cap.clone(), kind)].into(),
            ..CapabilitySet::default()
        }
    }

    /// Gives the unit that needs the setup, the unit whose tasks hold it back
    /// and the plain unit.
    fn units(&self) -> [ShardUnit; 3] {
        let needing = ShardUnit::from_duration_and_setups(
            to_millis(self.held),
            std::slice::from_ref(&self.cap),
        );
        let tagging = ShardUnit {
            delays: [self.cap.clone()].into(),
            ..ShardUnit::from_duration_and_setups(to_millis(self.tagged), &[])
        };
        let plain =
            ShardUnit::from_duration_and_setups(to_millis(self.free), &[]);
        [needing, tagging, plain]
    }
}

#[test]
fn a_setup_that_tagged_tasks_hold_back_starts_after_them() {
    check!().with_type::<DelayCase>().for_each(|case| {
        let caps = case.capabilities();
        let pools =
            pools_of(&pool_having(&case.pool, Vec::new()), &[case.lanes]);
        let [needing, tagging, plain] = case.units();
        let rate = f64::from(u8::from(case.lanes));
        let seconds = |millis: u16| f64::from(millis) / 1000.0 / rate;
        let start = if case.tagged == 0 {
            0.0
        } else {
            seconds(case.tagged)
        };
        let ready = start + f64::from(case.setup) + seconds(case.held);
        let mut draft = ShardDraft::new(0, &pools[0]);
        draft.take_unit(0, &needing);
        let adding = draft.estimate_finish_time(&tagging, &caps);
        let work = seconds(case.held) + seconds(case.tagged);
        assert!((adding - ready.max(work)).abs() < 1e-6);
        draft.take_unit(1, &tagging);
        let taken = draft.estimate_finish_time(&plain, &caps);
        let work = work + seconds(case.free);
        assert!((taken - ready.max(work)).abs() < 1e-6);
    });
}
