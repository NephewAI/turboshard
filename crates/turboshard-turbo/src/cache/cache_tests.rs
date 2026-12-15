//! Properties of cache lookups and artifact hashes, and the scenarios that talk
//! to a mock cache server.

mod connections;
mod helpers;
mod lookups;
mod stores;

use bolero::check;
use turboshard_plan::{CacheState, PlanStep, RunAttempt, RunId};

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
fn artifact_hashes_are_sixteen_hex_characters() {
    check!().with_type::<RunKey>().for_each(|key| {
        let hash = key.derive_plan_hash();
        assert_eq!(hash.len(), 16);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    });
}

#[test]
fn the_hash_changes_with_the_run_and_attempt() {
    check!()
        .with_type::<(RunKey, RunId)>()
        .for_each(|(key, run)| {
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
        });
}

#[test]
fn the_hash_changes_with_the_step_that_stored_the_plan() {
    check!()
        .with_type::<(RunKey, String)>()
        .for_each(|(key, text)| {
            let same = |step: PlanStep| {
                let moved = RunKey {
                    step,
                    ..key.clone()
                };
                moved.derive_plan_hash() == key.derive_plan_hash()
            };
            let job = PlanStep {
                job: text.clone(),
                ..key.step.clone()
            };
            let action = PlanStep {
                action: text.clone(),
                ..key.step.clone()
            };
            assert_eq!(same(job), *text == key.step.job);
            assert_eq!(same(action), *text == key.step.action);
        });
}
