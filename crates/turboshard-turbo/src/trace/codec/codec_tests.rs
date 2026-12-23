//! Property tests for the stored JSON text of a trace.

use bolero::check;

use super::*;

#[test]
fn a_trace_decodes_to_the_trace_that_was_encoded() {
    check!().with_type::<Trace>().for_each(|trace| {
        let text = TraceJson::encode_trace(trace).unwrap();
        assert_eq!(&text.decode_trace().unwrap(), trace);
    });
}

#[test]
fn an_unknown_format_version_is_refused() {
    check!().with_type::<Trace>().for_each(|trace| {
        let text = TraceJson::encode_trace(trace).unwrap();
        let future =
            text.as_text()
                .replacen(r#""version":"2""#, r#""version":"3""#, 1);
        assert!(TraceJson::from(future).decode_trace().is_err());
    });
}
