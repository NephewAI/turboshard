//! Property tests for packing.

mod choice;
mod helpers;
mod overlap;
mod owned;
mod wall;

use bolero::check;

use super::*;
use crate::runners::capabilities::CapabilitySet;
use crate::runners::pool::RunnerPool;
use helpers::packing_units::{PLAIN, fill_plain, pools_of, timed_units};

#[test]
fn every_unit_is_placed_once_no_runner_idles_and_every_shard_fits_the_average()
{
    check!().with_type::<(Vec<u16>, RunnerPool, u8)>().for_each(
        |(times, pool, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            let count = u64::try_from(lanes).unwrap_or(u64::MAX);
            let pools = pools_of(pool, &vec![PLAIN; lanes]);
            let units = timed_units(times);
            let total: u64 = times.iter().map(|time| u64::from(*time)).sum();
            let drafts = fill_plain(&units, &pools, &CapabilitySet::default());
            let mut placed: Vec<usize> =
                drafts.iter().flat_map(|d| d.units.clone()).collect();
            placed.sort_unstable();
            assert_eq!(placed, (0..units.len()).collect::<Vec<_>>());
            let busy = drafts.iter().filter(|d| !d.units.is_empty()).count();
            let filled = times.iter().all(|time| *time > 0);
            assert!(!filled || busy == lanes.min(times.len()));
            let fits = drafts.iter().all(|draft| {
                let held = draft.units.iter().filter_map(|at| times.get(*at));
                let smallest =
                    held.map(|time| u64::from(*time)).min().unwrap_or(0);
                let spread = smallest.saturating_mul(count.saturating_sub(1));
                let load =
                    draft.load.as_millis().try_into().unwrap_or(u64::MAX);
                let load = u64::saturating_mul(load, count);
                load <= total.saturating_add(spread)
            });
            assert!(fits);
        },
    );
}

#[test]
fn the_heaviest_unit_is_placed_first_and_ties_go_to_the_first_unit() {
    check!()
        .with_type::<(Vec<u16>, RunnerPool)>()
        .for_each(|(times, pool)| {
            let pools = pools_of(pool, &[PLAIN, PLAIN]);
            let units = timed_units(times);
            let drafts = fill_plain(&units, &pools, &CapabilitySet::default());
            let heaviest = times
                .iter()
                .enumerate()
                .max_by_key(|(at, time)| (*time, Reverse(*at)));
            let first = drafts.first().and_then(|d| d.units.first());
            assert_eq!(first, heaviest.map(|(at, _)| at).as_ref());
        });
}
