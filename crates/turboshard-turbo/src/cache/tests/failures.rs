//! Properties of stores and reads that fail.

use bolero::check;

use super::faulty_cache::FaultyCache;
use super::lookup_cases::LookupCases;
use crate::tests::support::block_on_case;
use crate::tests::support::{CaseBudget, CaseCount};

/// Cases the property runs.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES2: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn a_cache_that_cannot_stage_warns_and_stores_nothing() {
    check!().with_type::<FaultyCache>().for_each(|faults| {
        if CASES.spend_case() {
            let outcome = block_on_case(faults.check_faulty_cache());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_where_nothing_hits_still_answers_every_hash_as_a_miss() {
    check!().with_type::<LookupCases>().for_each(|lookups| {
        if CASES2.spend_case() {
            let outcome = block_on_case(
                lookups.with_missing_hashes().check_lookup_batches(),
            );
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
