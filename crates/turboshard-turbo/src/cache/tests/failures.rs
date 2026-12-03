//! Properties of stores and reads that fail.

use crate::tests::support::CaseCount;
use bolero::check;

use super::faulty_cache::FaultyCache;
use super::finished_cache::FinishedCache;
use super::lookup_cases::LookupCases;
use super::misread_plan::MisreadPlan;
use crate::cache::{CacheError, RemoteCache};
use crate::tests::support::{CaseBudget, WrittenWorkspace, block_on_case};

/// Fault cases run.
static FAULTS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);
/// Staging cases run, each covering every way a cache can fail to stage.
static STAGING: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    check!().with_type::<FaultyCache>().for_each(|faults| {
        if STAGING.spend_case() {
            let outcome = block_on_case(faults.check_faulty_cache());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[test]
fn a_relative_staging_path_fails_the_setup() {
    check!().with_type::<u8>().for_each(|name| {
        let written = WrittenWorkspace::create_empty();
        let settings = written.map(|written| written.turbo_settings());
        let staging = format!("relative{name}").into();
        let made = settings.map(|settings| {
            RemoteCache::connect_remote_cache(&settings, staging).map(|_| ())
        });
        assert!(matches!(made, Ok(Err(CacheError::Setup(_)))));
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_of_the_wrong_type_fails_to_parse() {
    check!().with_type::<MisreadPlan>().for_each(|misread| {
        if FAULTS.spend_case() {
            let outcome = block_on_case(misread.check_misread_plan());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finished_cache_warns_on_a_store_and_fails_to_finish_again() {
    check!().with_type::<FinishedCache>().for_each(|finished| {
        if FAULTS.spend_case() {
            let outcome = block_on_case(finished.check_after_finish());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_where_nothing_hits_still_answers_every_hash_as_a_miss() {
    check!().with_type::<LookupCases>().for_each(|lookups| {
        if FAULTS.spend_case() {
            let outcome = block_on_case(
                lookups.with_missing_hashes().check_lookup_batches(),
            );
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
