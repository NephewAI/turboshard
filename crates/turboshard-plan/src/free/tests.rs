//! Properties of free runners.

use bolero::check;

use super::*;

#[test]
fn free_runners_are_idle_online_runners_with_every_label_less_the_reserve() {
    check!()
        .with_type::<(Vec<RunnerState>, Vec<Label>, Reserve)>()
        .for_each(|(runners, labels, reserve)| {
            let probed = Probed::Runners(runners.clone());
            let free =
                Free::count(&PoolName::from("a"), probed, labels, *reserve);
            let idle = runners
                .iter()
                .filter(|r| {
                    r.presence == Connection::Online
                        && r.activity == Activity::Idle
                })
                .filter(|r| labels.iter().all(|label| r.labels.contains(label)))
                .count();
            let want = idle.saturating_sub(usize::from(reserve.0));
            assert_eq!(usize::from(free.runners.0), want);
        });
}

#[test]
fn a_failed_or_timed_out_probe_is_none_free() {
    check!()
        .with_type::<(bool, Vec<Label>, Reserve)>()
        .for_each(|(timed_out, labels, reserve)| {
            let probed = if *timed_out {
                Probed::TimedOut
            } else {
                Probed::Failed
            };
            let free =
                Free::count(&PoolName::from("a"), probed, labels, *reserve);
            assert_eq!(free.runners, FreeRunners(0));
        });
}

#[test]
fn more_reserve_never_frees_more() {
    check!()
        .with_type::<(Vec<RunnerState>, Reserve, Reserve)>()
        .for_each(|(runners, low, high)| {
            let (low, high) = if low <= &high.clone() {
                (*low, *high)
            } else {
                (*high, *low)
            };
            let count = |reserve| {
                let probed = Probed::Runners(runners.clone());
                Free::count(&PoolName::from("a"), probed, &[], reserve).runners
            };
            assert!(count(high) <= count(low));
        });
}
