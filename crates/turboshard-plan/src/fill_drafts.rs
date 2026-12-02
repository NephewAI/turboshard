//! Packing: each unit, heaviest first, onto the runner that finishes first.

use std::cmp::Reverse;

use crate::capability_set::CapabilitySet;
use crate::duration::DurationMillis;
use crate::names::CapName;
use crate::routing_class::RoutingClass;
use crate::runner_shard::ShardDraft;
use crate::shard_unit::ShardUnit;

impl ShardDraft<'_> {
    /// The time to set up what the unit needs and this runner lacks.
    fn extra_setup_time(
        &self,
        unit: &ShardUnit,
        caps: &CapabilitySet,
    ) -> DurationMillis {
        let needed = |name: &&CapName| {
            unit.setup.contains(*name)
                && !self.pool.has.contains(*name)
                && !self.setup.contains(*name)
        };
        let unpaid = caps.setup_capabilities().filter(|(name, _)| needed(name));
        unpaid
            .map(|(_, seconds)| DurationMillis::from(seconds))
            .sum()
    }

    /// When the runner would finish if it took the unit too, in milliseconds.
    fn finish_with(&self, unit: &ShardUnit, caps: &CapabilitySet) -> f64 {
        let shard = &self.pool.shard;
        let rate = shard.speed.as_factor()
            * f64::from(shard.concurrency.as_number().get());
        let work = self.load.saturating_plus(unit.duration).to_f64() / rate;
        let setup = self
            .setup_time
            .saturating_plus(self.extra_setup_time(unit, caps));
        setup.to_f64() + work
    }

    /// Puts the unit on the runner.
    fn take_unit(&mut self, at: usize, unit: &ShardUnit, caps: &CapabilitySet) {
        self.setup_time = self
            .setup_time
            .saturating_plus(self.extra_setup_time(unit, caps));
        let pool = self.pool;
        let runs = unit.setup.iter().filter(|name| !pool.has.contains(name));
        self.setup.extend(runs.cloned());
        self.needs
            .extend(unit.host.iter().chain(&unit.setup).cloned());
        self.load = self.load.saturating_plus(unit.duration);
        self.runs.extend(unit.runs.iter().copied());
        self.planned.extend(unit.tasks.iter().cloned());
        self.units.push(at);
    }
}

/// Deals a class's units onto its runners, heaviest first, to the earliest.
pub(crate) fn fill_drafts(
    class: &RoutingClass,
    units: &[ShardUnit],
    drafts: &mut [ShardDraft<'_>],
    caps: &CapabilitySet,
) {
    let mut order: Vec<(usize, &ShardUnit)> = class
        .units
        .iter()
        .filter_map(|at| Some((*at, units.get(*at)?)))
        .collect();
    order.sort_by_key(|(at, unit)| (Reverse(unit.duration), *at));
    order.into_iter().fold(drafts, |drafts, (at, unit)| {
        let finish = |d: &ShardDraft<'_>| d.finish_with(unit, caps);
        let best = drafts
            .iter_mut()
            .min_by(|a, b| finish(a).total_cmp(&finish(b)));
        if let Some(draft) = best {
            draft.take_unit(at, unit, caps);
        }
        drafts
    });
}

#[cfg(test)]
mod tests;
