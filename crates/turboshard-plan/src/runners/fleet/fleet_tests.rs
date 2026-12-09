//! Property tests for free runners.

use bolero::check;

use super::*;

#[test]
fn free_runners_are_idle_online_runners_with_every_label_less_the_reserve() {
    check!()
        .with_type::<(Vec<RunnerState>, Vec<Label>, RunnerReserve)>()
        .for_each(|(runners, labels, reserve)| {
            let probed = ProbeResult::Runners(runners.clone());
            let free = FreeFleet::count_free(
                &PoolName::from("a"),
                probed,
                labels,
                *reserve,
            );
            let idle = runners
                .iter()
                .filter(|r| {
                    r.presence == RunnerConnection::Online
                        && r.activity == RunnerJobState::Idle
                })
                .filter(|r| labels.iter().all(|label| r.labels.contains(label)))
                .count();
            let want = idle.saturating_sub(usize::from(reserve.0));
            assert_eq!(usize::from(free.runners.0), want);
        });
}

#[test]
fn an_unavailable_probe_is_none_free() {
    check!()
        .with_type::<(Vec<Label>, RunnerReserve)>()
        .for_each(|(labels, reserve)| {
            let free = FreeFleet::count_free(
                &PoolName::from("a"),
                ProbeResult::Unavailable,
                labels,
                *reserve,
            );
            assert_eq!(free.runners, FreeRunners(0));
        });
}
