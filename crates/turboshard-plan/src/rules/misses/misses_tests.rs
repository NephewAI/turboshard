//! The properties of the miss limit.

use bolero::{check, produce};

use super::{MissCap, MissCount, MissLimit};
use crate::tasks::input::TaskKey;

#[test]
fn a_plan_fails_only_when_the_tasks_that_count_pass_the_limit() {
    let missed = produce::<Vec<TaskKey>>().with().len(0usize..=4);
    check!()
        .with_generator((produce::<MissLimit>(), 0u32..=4, missed))
        .for_each(|(limit, most, missed)| {
            let most = MissCount(*most);
            let limit = MissLimit {
                most,
                ..limit.clone()
            };
            let counts = |key: &&TaskKey| !limit.except.contains(&key.task);
            let counted: Vec<_> = missed.iter().filter(counts).collect();
            let count = MissCount(u32::try_from(counted.len()).unwrap());
            match limit.check_missed(missed) {
                Ok(()) => assert!(count <= most),
                Err(error) => {
                    assert!(count > most);
                    assert!(error.missed.iter().eq(counted));
                }
            }
        });
}

#[test]
fn a_runs_own_limit_replaces_only_the_number() {
    check!()
        .with_type::<(Option<MissLimit>, Option<MissCap>)>()
        .for_each(|(configured, run)| {
            let picked = MissLimit::pick_for_run(configured.as_ref(), *run);
            match run {
                None => assert_eq!(picked, *configured),
                Some(MissCap::Off) => assert_eq!(picked, None),
                Some(MissCap::Most(most)) => {
                    let picked = picked.expect("a limit");
                    let kept = configured.clone().unwrap_or_default();
                    assert_eq!(picked.most, *most);
                    assert_eq!(picked.except, kept.except);
                    assert_eq!(picked.hint, kept.hint);
                }
            }
        });
}

#[test]
fn a_limit_reads_back_from_its_text() {
    check!().with_type::<MissCount>().for_each(|count| {
        let read: MissCap = count.to_string().parse().expect("a limit");
        assert_eq!(read, MissCap::Most(*count));
    });
}
