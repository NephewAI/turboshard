//! Properties of traces and bundles kept undecoded.

use bolero::check;

use super::*;

#[test]
fn a_stored_bundle_decodes_to_the_traces_written_and_writes_back_as_read() {
    check!()
        .with_type::<[Option<Trace>; 2]>()
        .for_each(|written| {
            let written: Vec<Trace> =
                written.iter().flatten().cloned().collect();
            let traces = written
                .iter()
                .map(|trace| StoredTrace::store_trace(trace).unwrap())
                .collect();
            let text = serde_json::to_string(&StoredBundle { traces }).unwrap();
            let stored = StoredBundle::decode_stored_bundle(&text).unwrap();
            let decoded: Vec<Trace> = stored
                .traces
                .iter()
                .map(|trace| trace.decode_stored().unwrap())
                .collect();
            assert_eq!(decoded, written);
            assert_eq!(serde_json::to_string(&stored).unwrap(), text);
        });
}

#[test]
fn stored_traces_are_equal_when_their_text_is() {
    check!().with_type::<Trace>().for_each(|trace| {
        let first = StoredTrace::store_trace(trace).unwrap();
        assert_eq!(first, StoredTrace::store_trace(trace).unwrap());
    });
}

#[test]
fn a_stored_trace_keeps_its_identity_and_decodes_back() {
    check!().with_type::<Trace>().for_each(|trace| {
        let stored = StoredTrace::store_trace(trace).unwrap();
        assert_eq!(stored.identity(), &trace.identity);
        assert_eq!(&stored.decode_stored().unwrap(), trace);
    });
}

#[test]
fn a_trace_with_a_body_that_is_not_a_trace_stores_but_does_not_decode() {
    let text = r#"{"traces":[{"identity":{"task":"app#check","task_hash":null,
        "weak_key":null,"run":1,"attempt":1,"shard":"s"},"paths":5}]}"#;
    let bundle = StoredBundle::decode_stored_bundle(text).unwrap();
    assert!(
        bundle
            .traces
            .iter()
            .all(|trace| trace.decode_stored().is_err())
    );
    assert_eq!(bundle.traces.len(), 1);
}

#[test]
fn a_trace_without_an_identity_fails_the_bundle() {
    assert!(StoredBundle::decode_stored_bundle(r#"{"traces":[{}]}"#).is_err());
}
