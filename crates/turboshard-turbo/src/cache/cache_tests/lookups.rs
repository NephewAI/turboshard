//! Hash lookups against a mock server that expects each batch exactly once.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::time::Duration;

use httpmock::Method;
use rstest::rstest;
use serde_json::{Value, json};
use tracing::instrument::WithSubscriber as _;
use turboshard_plan::TaskHash;

use super::helpers::WarningCounter;
use super::helpers::{ConnectedCache, MOCK_SERVER, WaitLimit};
use crate::cache::CacheLookup;
use crate::lib_tests::helpers::open_case_number;

/// Decides from a hash's number whether the mock cache holds it.
type Holds = fn(u32) -> bool;

/// Returns the hash text that turbo sends for a hash number.
fn render_hash(number: u32) -> TaskHash {
    TaskHash::from(format!("{number:016x}"))
}

/// Returns the answer that the mock gives one batch: a recorded duration for
/// the hashes it holds, and `null` for the rest.
fn render_batch_answer(holds: Holds, batch: &[(u32, String)]) -> Value {
    let answer = |(number, text): &(u32, String)| {
        let hit = json!({"size": 12, "taskDurationMs": number.saturating_add(1),
            "sha": "abc", "dirtyHash": "def"});
        let held = holds(*number);
        (text.clone(), if held { hit } else { Value::Null })
    };
    Value::Object(batch.iter().map(answer).collect())
}

#[rstest]
#[case::nothing_asked(vec![], |_: u32| true, WaitLimit::Default, 0)]
#[case::one_hit(vec![7], |_: u32| true, WaitLimit::Default, 0)]
#[case::one_miss(vec![7], |_: u32| false, WaitLimit::Default, 1)]
#[case::one_full_batch(
    (0..100).collect(), |n: u32| n.is_multiple_of(2), WaitLimit::Default, 0
)]
#[case::one_hash_over_a_full_batch(
    (0..101).collect(), |n: u32| n.is_multiple_of(3), WaitLimit::Default, 0
)]
#[case::twenty_batches(
    (0..2000).collect(), |n: u32| n.is_multiple_of(5), WaitLimit::Default, 0
)]
#[case::three_batches(
    (0..250).collect(), |n: u32| !n.is_multiple_of(4), WaitLimit::Default, 0
)]
#[case::nothing_hits_across_batches(
    (0..250).collect(), |_: u32| false, WaitLimit::Default, 1
)]
#[case::repeats_are_answered_once(
    vec![5, 5, 6, 5, 6], |n: u32| n == 5, WaitLimit::Default, 0
)]
#[case::unlimited_wait(
    (0..120).collect(), |n: u32| !n.is_multiple_of(2), WaitLimit::Unlimited, 0
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_query_sends_batches_of_at_most_100_and_answers_every_hash_once(
    #[case] asked: Vec<u32>,
    #[case] holds: Holds,
    #[case] limit: WaitLimit,
    #[case] warnings: usize,
) {
    let prefix = format!("/lookup-{}", open_case_number());
    let distinct: BTreeSet<u32> = asked.iter().copied().collect();
    let numbered: Vec<(u32, String)> = distinct
        .iter()
        .map(|number| (*number, render_hash(*number).to_string()))
        .collect();
    let mut mocks = Vec::new();
    for batch in numbered.chunks(100) {
        let hashes: Vec<&String> = batch.iter().map(|(_, text)| text).collect();
        let body = render_batch_answer(holds, batch);
        let mock = MOCK_SERVER
            .mock_async(|when, then| {
                when.method(Method::POST)
                    .path(format!("{prefix}/v8/artifacts"))
                    .json_body(json!({ "hashes": hashes }));
                then.status(200).json_body(body);
            })
            .await;
        mocks.push(mock);
    }
    let connected = ConnectedCache::connect_to(&prefix, limit);
    let hashes: Vec<TaskHash> =
        asked.iter().copied().map(render_hash).collect();
    let counter = WarningCounter::default();
    let answers = connected
        .cache
        .lookup_hashes(&hashes)
        .with_subscriber(counter.clone())
        .await;
    for mock in &mocks {
        mock.assert_calls_async(1).await;
    }
    let expected: BTreeMap<TaskHash, CacheLookup> = distinct
        .iter()
        .map(|number| {
            let lookup = if holds(*number) {
                CacheLookup::Hit(Duration::from_millis(u64::from(
                    number.saturating_add(1),
                )))
            } else {
                CacheLookup::Miss
            };
            (render_hash(*number), lookup)
        })
        .collect();
    assert_eq!(answers, expected);
    assert_eq!(counter.0.load(Ordering::Relaxed), warnings);
}
