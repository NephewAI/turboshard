//! Properties of stores and reads that fail.

use crate::tests::support::Cases;
use bolero::check;
use turboshard_plan::CacheState;

use super::faults::Faults;
use super::finished::Finished;
use super::lookups::Lookups;
use super::misread::Misread;
use crate::turbo::cache::{Answers, CacheError, Lookup, RemoteCache, Staging};
use crate::turbo::tests::support::{Block, Budget, Written};

/// Fault cases run.
static FAULTS: Budget = Budget::of(Cases::SOME);

#[test]
fn states_and_durations_follow_the_hits() {
    check!().with_type::<Answers>().for_each(|answers| {
        let states = answers.states();
        let durations = answers.durations();
        assert_eq!(states.len(), answers.0.len());
        for (hash, lookup) in &answers.0 {
            let hit = matches!(lookup, Lookup::Hit(_));
            assert_eq!(states.get(hash) == Some(&CacheState::Hit), hit);
            assert_eq!(durations.contains_key(hash), hit);
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    check!().with_type::<Faults>().for_each(|faults| {
        if FAULTS.spend() {
            let outcome = Block::on(faults.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[test]
fn a_relative_staging_path_fails_the_setup() {
    check!().with_type::<u8>().for_each(|name| {
        let written = Written::mock_only();
        let settings = written.map(|written| written.settings());
        let staging = Staging(format!("relative{name}").into());
        let made = settings.map(|settings| {
            RemoteCache::connect(&settings, staging).map(|_| ())
        });
        assert!(matches!(made, Ok(Err(CacheError::Setup(_)))));
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_of_the_wrong_type_fails_to_parse() {
    check!().with_type::<Misread>().for_each(|misread| {
        if FAULTS.spend() {
            let outcome = Block::on(misread.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finished_cache_warns_on_a_store_and_fails_to_finish_again() {
    check!().with_type::<Finished>().for_each(|finished| {
        if FAULTS.spend() {
            let outcome = Block::on(finished.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_where_nothing_hits_still_answers_every_hash_as_a_miss() {
    check!().with_type::<Lookups>().for_each(|lookups| {
        if FAULTS.spend() {
            let outcome = Block::on(lookups.missing().check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
