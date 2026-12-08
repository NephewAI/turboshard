//! Properties of cache stores and lookups that fail.

use bolero::check;

use super::helpers::faulty_cache::FaultyCache;
use super::helpers::lookup_cases::LookupCases;
use crate::lib_tests::helpers::workspace_runs::block_on_case;

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    check!()
        .with_type::<FaultyCache>()
        .with_iterations(12)
        .for_each(|faults| {
            let outcome = block_on_case(faults.check_faulty_cache());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_where_nothing_hits_still_answers_every_hash_as_a_miss() {
    check!()
        .with_type::<LookupCases>()
        .with_iterations(12)
        .for_each(|lookups| {
            let outcome = block_on_case(
                lookups.with_missing_hashes().check_lookup_batches(),
            );
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
