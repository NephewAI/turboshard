//! Properties of packing.

mod choice;
mod support;

use bolero::check;

use super::*;

#[test]
fn packing_places_every_unit_once() {
    check!().with_type::<UnitPacking>().for_each(|packing| {
        let packed = packing.pack_units();
        assert_eq!(packed.len(), packing.lanes.len());
        let mut placed: Vec<UnitIndex> = packed.concat();
        placed.sort_unstable();
        let every: Vec<UnitIndex> =
            (0..packing.demands.len()).map(UnitIndex).collect();
        assert_eq!(placed, every);
    });
}

#[test]
fn equal_runners_leave_none_empty_while_there_are_units_to_go_round() {
    check!().with_type::<(Vec<DurationMillis>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            if weights.iter().any(|weight| weight.0 == 0) {
                return;
            }
            let packed =
                UnitPacking::plain_packing(weights, lanes).pack_units();
            let busy = packed.iter().filter(|units| !units.is_empty()).count();
            assert_eq!(busy, lanes.min(weights.len()));
        },
    );
}

#[test]
fn every_shard_fits_under_the_average_once_its_smallest_unit_is_set_aside() {
    check!().with_type::<(Vec<DurationMillis>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            let packing = UnitPacking::plain_packing(weights, lanes);
            let count = u64::try_from(lanes).unwrap_or(u64::MAX);
            let total: u64 = weights.iter().map(|weight| weight.0).sum();
            packing.pack_units().into_iter().for_each(|units| {
                let smallest = units
                    .iter()
                    .filter_map(|at| weights.get(at.0))
                    .map(|weight| weight.0)
                    .min();
                let spread = smallest
                    .unwrap_or(0)
                    .saturating_mul(count.saturating_sub(1));
                let load = packing.lane_load(&units).saturating_mul(count);
                assert!(load <= total.saturating_add(spread));
            });
        },
    );
}

#[test]
fn the_heaviest_unit_is_placed_first_and_ties_go_to_the_first_unit() {
    check!().with_type::<(Vec<DurationMillis>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            let packed =
                UnitPacking::plain_packing(weights, lanes).pack_units();
            let heaviest = weights
                .iter()
                .enumerate()
                .max_by_key(|(at, weight)| (weight.0, std::cmp::Reverse(*at)))
                .map(|(at, _)| UnitIndex(at));
            let first = packed.first().and_then(|units| units.first()).copied();
            assert_eq!(first, heaviest);
        },
    );
}
