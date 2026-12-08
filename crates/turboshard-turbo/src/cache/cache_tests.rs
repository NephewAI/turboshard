//! Properties of cache lookups and artifact hashes, and the scenarios that talk
//! to a mock cache server.

mod helpers;
mod lookups;
mod stores;

use bolero::check;
use turboshard_plan::{CacheState, RunAttempt, RunId, ShardName};

use super::{CacheLookup, RunKey};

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
