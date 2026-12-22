//! Properties of the trace bundle.

use bolero::check;

use super::*;

#[test]
fn a_bundle_reads_back_as_written() {
    check!().with_type::<TraceBundle>().for_each(|bundle| {
        let text = bundle.encode_bundle().unwrap();
        assert_eq!(&TraceBundle::decode_bundle(&text).unwrap(), bundle);
    });
}

#[test]
fn candidates_have_the_task_and_the_weak_key() {
    check!()
        .with_type::<(TraceBundle, Trace)>()
        .for_each(|(bundle, probe)| {
            let Some(weak) = probe.identity.weak_key.as_ref() else {
                return;
            };
            let task = &probe.identity.task;
            bundle.find_candidates(task, weak).for_each(|found| {
                assert_eq!(found.identity.task, *task);
                assert_eq!(found.identity.weak_key.as_ref(), Some(weak));
            });
        });
}
