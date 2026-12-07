//! Properties of cache lookups, artifact hashes and the plan and failed lists
//! that the cache stores.

mod connected_cache;
mod failures;
mod faulty_cache;
mod hash_probe;
mod lookup_cases;
mod store_round_trip;

use bolero::check;
use bolero_generator::produce;
use turboshard_plan::ShardName;

use self::lookup_cases::LookupCases;
use self::store_round_trip::StoreRoundTrip;
use super::batched::is_total_miss;
use super::{CacheLookup, RunKey};
use crate::tests::support::block_on_case;
use turboshard_plan::{CacheState, RunAttempt, RunId};

#[tokio::test(flavor = "multi_thread")]
async fn a_query_sends_batches_of_at_most_100_and_answers_every_hash_once() {
    check!()
        .with_type::<LookupCases>()
        .with_iterations(12)
        .for_each(|lookups| {
            let outcome = block_on_case(lookups.check_lookup_batches());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[test]
fn a_lookup_reads_as_hit_or_miss_for_the_plan() {
    check!().with_type::<CacheLookup>().for_each(|lookup| {
        let state = CacheState::from(lookup);
        assert!(matches!(
            (lookup, state),
            (CacheLookup::Hit(_), CacheState::Hit)
                | (CacheLookup::Miss, CacheState::Miss)
        ));
    });
}

#[test]
fn artifact_hashes_are_sixteen_hex_characters_and_plan_differs_from_failed() {
    check!()
        .with_type::<(RunKey, ShardName)>()
        .for_each(|(key, shard)| {
            let hashes =
                [key.derive_plan_hash(), key.derive_failed_hash(shard)];
            let hex = |hash: &String| {
                let text = hash.as_str();
                text.len() == 16 && text.chars().all(|c| c.is_ascii_hexdigit())
            };
            assert!(hashes.iter().all(hex));
            assert_ne!(hashes[0], hashes[1]);
        });
}

#[test]
fn the_hash_changes_with_the_run_attempt_and_shard_only() {
    check!()
        .with_type::<(RunKey, RunId, ShardName, ShardName)>()
        .for_each(|(key, run, shard, other_shard)| {
            let moved = RunKey {
                run: *run,
                ..key.clone()
            };
            assert_eq!(
                moved.derive_plan_hash() == key.derive_plan_hash(),
                run == &key.run
            );
            let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
            let later = RunKey {
                attempt,
                ..key.clone()
            };
            assert_ne!(later.derive_plan_hash(), key.derive_plan_hash());
            let same = key.derive_failed_hash(other_shard)
                == key.derive_failed_hash(shard);
            assert_eq!(same, other_shard == shard);
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_plan_and_failed_list_read_back_from_another_cache() {
    check!()
        .with_type::<StoreRoundTrip>()
        .with_iterations(12)
        .for_each(|stores| {
            let outcome = block_on_case(stores.check_round_trip());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[test]
fn only_a_non_empty_answer_with_no_hit_is_a_total_miss() {
    check!()
        .with_generator(produce::<Vec<CacheLookup>>().with().len(0usize..=3))
        .for_each(|lookups| {
            let hit =
                |lookup: &CacheLookup| matches!(lookup, CacheLookup::Hit(_));
            let wanted = !lookups.is_empty() && !lookups.iter().any(hit);
            assert_eq!(is_total_miss(lookups.iter()), wanted);
        });
}
