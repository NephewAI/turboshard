//! Packing of units onto shard drafts, heaviest unit first: onto the runner
//! that finishes first, or, with a wall target, onto free runners up to it.

use std::cmp::Reverse;
use std::time::Duration;

use crate::names::CapName;
use crate::runners::capabilities::CapabilitySet;
use crate::runners::routing::RoutingClass;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;
use unit_fit::UnitFit;

mod unit_fit;

impl ShardDraft<'_> {
    /// Returns whether the runner would run the setup for the unit: the unit
    /// needs it and the pool lacks it.
    fn runs_setup_for(&self, name: &CapName, unit: &ShardUnit) -> bool {
        unit.setup.contains(name) && !self.pool.has.contains(name)
    }

    /// Returns the task time of the units, the new one included, that hold the
    /// setup back with `before:` tags.
    fn sum_delay_load(&self, name: &CapName, unit: &ShardUnit) -> Duration {
        let held = self.delay_load.get(name).copied().unwrap_or_default();
        let added = if unit.delays.contains(name) {
            unit.duration
        } else {
            Duration::ZERO
        };
        held.saturating_add(added)
    }

    /// Estimates when the runner would finish if it took the unit too, in
    /// seconds. Setups run beside the tasks and each other, and only the units
    /// that need a setup wait for it, so the runner finishes when its work is
    /// done or when its slowest setup plus the work that waits for it is. No
    /// task starts before the `before-tasks` setups are ready, so all the work
    /// follows the slowest of them. A setup that tasks hold back with `before:`
    /// tags starts only after those tasks. The pool's time factor scales the
    /// work but not the setups.
    fn estimate_finish_time(
        &self,
        unit: &ShardUnit,
        caps: &CapabilitySet,
    ) -> f64 {
        let rate = f64::from(self.pool.shard.measure_throughput()) / 100.0;
        let slowdown = f64::from(self.pool.shard.time_factor);
        let seconds = |time: Duration| time.as_secs_f64() * slowdown / rate;
        let runs = |name: &CapName| {
            self.setup.contains(name) || self.runs_setup_for(name, unit)
        };
        let setups = caps.setup_capabilities().filter(|(name, _)| runs(name));
        let before = caps
            .before_task_setups()
            .filter(|(name, _)| runs(name))
            .map(|(_, setup)| setup.as_secs_f64())
            .fold(0.0, f64::max);
        let work = before + seconds(self.load.saturating_add(unit.duration));
        let gated = setups.map(|(name, setup)| {
            let held = self.setup_load.get(name).copied().unwrap_or_default();
            let added = if self.runs_setup_for(name, unit) {
                unit.duration
            } else {
                Duration::ZERO
            };
            let delay = seconds(self.sum_delay_load(name, unit));
            let start = if delay > 0.0 { before + delay } else { 0.0 };
            (start + setup.as_secs_f64()).max(before)
                + seconds(held.saturating_add(added))
        });
        gated.fold(work, f64::max)
    }

    /// Puts the unit on the runner and updates the runner's load, setups and
    /// needs.
    fn take_unit(&mut self, at: usize, unit: &ShardUnit) {
        let pool = self.pool;
        let runs = unit.setup.iter().filter(|name| !pool.has.contains(name));
        runs.for_each(|name| {
            let held = self.setup_load.entry(name.clone()).or_default();
            *held = held.saturating_add(unit.duration);
            self.setup.insert(name.clone());
        });
        unit.delays.iter().for_each(|name| {
            let held = self.delay_load.entry(name.clone()).or_default();
            *held = held.saturating_add(unit.duration);
        });
        self.needs
            .extend(unit.host.iter().chain(&unit.setup).cloned());
        self.load = self.load.saturating_add(unit.duration);
        self.runs.extend(unit.runs.iter().copied());
        self.planned.extend(unit.tasks.iter().cloned());
        self.units.push(at);
    }
}

impl RoutingClass {
    /// Deals the class's units onto the drafts, heaviest first. Without a wall
    /// target each unit goes onto the draft that finishes earliest, the less
    /// loaded one on a tie. With one, each unit goes first onto the free draft
    /// that it fills best within the target, and only a unit that fits no free
    /// draft is balanced across the paid drafts. A class with no paid draft
    /// ignores the target, because balancing costs nothing there.
    pub(crate) fn pack_units(
        &self,
        units: &[ShardUnit],
        drafts: &mut [ShardDraft<'_>],
        caps: &CapabilitySet,
        wall: Option<Duration>,
    ) {
        let mut order: Vec<(usize, &ShardUnit)> = self
            .units
            .iter()
            .filter_map(|at| Some((*at, units.get(*at)?)))
            .collect();
        order.sort_by_key(|(at, unit)| (Reverse(unit.duration), *at));
        let has_paid = drafts.iter().any(|d| !d.pool.cost.is_free());
        let wall = wall.filter(|_| has_paid);
        order.into_iter().fold(drafts, |drafts, (at, unit)| {
            let best = UnitFit { unit, caps }.choose_draft(drafts, wall);
            if let Some(draft) = best.and_then(|at| drafts.get_mut(at)) {
                draft.take_unit(at, unit);
            }
            drafts
        });
    }
}

#[cfg(test)]
mod packing_tests;
