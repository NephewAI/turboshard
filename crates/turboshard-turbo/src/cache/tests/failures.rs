//! Properties of stores and reads that fail.

use crate::tests::support::Cases;
use bolero::check;

use super::faults::Faults;
use super::finished::Finished;
use super::lookups::Lookups;
use super::misread::Misread;
use crate::cache::{CacheError, RemoteCache};
use crate::tests::support::{Block, Budget, Written};

/// Fault cases run.
static FAULTS: Budget = Budget::of(Cases::SOME);
/// Staging cases run, each covering every way a cache can fail to stage.
static STAGING: Budget = Budget::of(Cases::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    check!().with_type::<Faults>().for_each(|faults| {
        if STAGING.spend() {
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
        let staging = format!("relative{name}").into();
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
