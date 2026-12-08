//! Packing of units onto shard drafts, heaviest unit first, onto the runner
//! that finishes first.

use std::cmp::Reverse;
use std::time::Duration;

use crate::duration::sum_saturating;
use crate::names::CapName;
use crate::runners::capabilities::CapabilitySet;
use crate::runners::routing::RoutingClass;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

impl ShardDraft<'_> {
    /// Sums the setup time of the capabilities that the unit needs and this
    /// runner lacks.
    fn sum_unpaid_setup_time(
        &self,
        unit: &ShardUnit,
        caps: &CapabilitySet,
    ) -> Duration {
        let needed = |name: &&CapName| {
            unit.setup.contains(*name)
                && !self.pool.has.contains(*name)
                && !self.setup.contains(*name)
        };
        let unpaid = caps.setup_capabilities().filter(|(name, _)| needed(name));
        sum_saturating(unpaid.map(|(_, seconds)| seconds))
    }

    /// Estimates when the runner would finish if it took the unit too, in
    /// seconds.
    fn estimate_finish_time(
        &self,
        unit: &ShardUnit,
        caps: &CapabilitySet,
    ) -> f64 {
        let shard = &self.pool.shard;
        let rate =
            f64::from(shard.speed) * f64::from(u8::from(shard.concurrency));
        let work = self.load.saturating_add(unit.duration).as_secs_f64() / rate;
        let setup = self
            .setup_time
            .saturating_add(self.sum_unpaid_setup_time(unit, caps));
        setup.as_secs_f64() + work
    }

    /// Puts the unit on the runner and updates the runner's load, setups and
    /// needs.
    fn take_unit(&mut self, at: usize, unit: &ShardUnit, caps: &CapabilitySet) {
        self.setup_time = self
            .setup_time
            .saturating_add(self.sum_unpaid_setup_time(unit, caps));
        let pool = self.pool;
        let runs = unit.setup.iter().filter(|name| !pool.has.contains(name));
        self.setup.extend(runs.cloned());
        self.needs
            .extend(unit.host.iter().chain(&unit.setup).cloned());
        self.load = self.load.saturating_add(unit.duration);
        self.runs.extend(unit.runs.iter().copied());
        self.planned.extend(unit.tasks.iter().cloned());
        self.units.push(at);
    }
}

impl RoutingClass {
    /// Deals the class's units onto the drafts, heaviest first, each onto the
    /// draft that finishes earliest.
    pub(crate) fn pack_units(
        &self,
        units: &[ShardUnit],
        drafts: &mut [ShardDraft<'_>],
        caps: &CapabilitySet,
    ) {
        let mut order: Vec<(usize, &ShardUnit)> = self
            .units
            .iter()
            .filter_map(|at| Some((*at, units.get(*at)?)))
            .collect();
        order.sort_by_key(|(at, unit)| (Reverse(unit.duration), *at));
        order.into_iter().fold(drafts, |drafts, (at, unit)| {
            let finish =
                |d: &ShardDraft<'_>| d.estimate_finish_time(unit, caps);
            let best = drafts
                .iter_mut()
                .min_by(|a, b| finish(a).total_cmp(&finish(b)));
            if let Some(draft) = best {
                draft.take_unit(at, unit, caps);
            }
            drafts
        });
    }
}

#[cfg(test)]
mod packing_tests;
