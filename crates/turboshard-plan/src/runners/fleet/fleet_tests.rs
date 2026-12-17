//! Property tests for free runners.

use bolero::check;

use super::*;

/// Counts the idle, online runners that carry every label.
fn count_idle(runners: &[RunnerState], labels: &[Label]) -> usize {
    runners
        .iter()
        .filter(|r| {
            r.presence == RunnerConnection::Online
                && r.activity == RunnerJobState::Idle
        })
        .filter(|r| labels.iter().all(|label| r.labels.contains(label)))
        .count()
}

#[test]
fn free_runners_are_idle_online_runners_with_every_label_less_the_reserve() {
    check!()
        .with_type::<(Vec<RunnerState>, Vec<Label>, RunnerReserve)>()
        .for_each(|(runners, labels, reserve)| {
            let probed = ProbeResult::Runners(runners.clone());
            let queue = FleetQueue {
                jobs: &[],
                labels: &[],
            };
            let pool = PoolName::from("a");
            let free =
                FreeFleet::count_free(&pool, &probed, labels, *reserve, queue);
            let want = count_idle(runners, labels)
                .saturating_sub(usize::from(reserve.0));
            assert_eq!(usize::from(free.runners.0), want);
        });
}

#[test]
fn each_queued_job_with_every_queue_label_takes_one_free_runner_away() {
    check!()
        .with_type::<(Vec<RunnerState>, Vec<QueuedJob>, Vec<Label>)>()
        .for_each(|(runners, jobs, queue_labels)| {
            let probed = ProbeResult::Runners(runners.clone());
            let queue = FleetQueue {
                jobs,
                labels: queue_labels,
            };
            let pool = PoolName::from("a");
            let reserve = RunnerReserve(0);
            let free =
                FreeFleet::count_free(&pool, &probed, &[], reserve, queue);
            let waiting = jobs
                .iter()
                .filter(|job| {
                    !queue_labels.is_empty()
                        && queue_labels
                            .iter()
                            .all(|label| job.labels.contains(label))
                })
                .count();
            let want = count_idle(runners, &[]).saturating_sub(waiting);
            assert_eq!(usize::from(free.runners.0), want);
        });
}

#[test]
fn an_unavailable_probe_is_none_free() {
    check!()
        .with_type::<(Vec<Label>, RunnerReserve, Vec<QueuedJob>, Vec<Label>)>()
        .for_each(|(labels, reserve, jobs, queue_labels)| {
            let queue = FleetQueue {
                jobs,
                labels: queue_labels,
            };
            let pool = PoolName::from("a");
            let probed = ProbeResult::Unavailable;
            let free =
                FreeFleet::count_free(&pool, &probed, labels, *reserve, queue);
            assert_eq!(free.runners, FreeRunners(0));
        });
}

#[test]
fn the_census_splits_online_runners_and_ends_with_the_free_count() {
    check!()
        .with_type::<(ProbeResult, Vec<Label>, RunnerReserve)>()
        .for_each(|(probed, labels, reserve)| {
            let queue = FleetQueue {
                jobs: &[],
                labels: &[],
            };
            let pool = PoolName::from("a");
            let free =
                FreeFleet::count_free(&pool, probed, labels, *reserve, queue);
            let census = &free.census;
            assert_eq!(census.online, census.busy.saturating_add(census.idle));
            let text = census.to_string();
            assert!(text.ends_with(&format!("{} free", free.runners.0)));
            let empty = *probed == ProbeResult::Runners(Vec::new());
            assert_eq!(text.contains("check the token's scope"), empty);
            let unavailable = *probed == ProbeResult::Unavailable;
            assert_eq!(text.starts_with("no runner list"), unavailable);
        });
}

#[test]
fn a_census_of_listed_runners_prints_its_counts() {
    check!()
        .with_type::<(RunnerState, Vec<RunnerState>, RunnerReserve)>()
        .for_each(|(first, rest, reserve)| {
            let runners = std::iter::once(first.clone())
                .chain(rest.iter().cloned())
                .collect();
            let queue = FleetQueue {
                jobs: &[],
                labels: &[],
            };
            let pool = PoolName::from("a");
            let probed = ProbeResult::Runners(runners);
            let free =
                FreeFleet::count_free(&pool, &probed, &[], *reserve, queue);
            let census = &free.census;
            let counts = format!(
                "{} online, {} busy, {} idle, 0 queued, reserve {}",
                census.online, census.busy, census.idle, reserve.0
            );
            assert!(census.to_string().starts_with(&counts));
        });
}

#[test]
fn a_fleet_is_offline_when_runners_are_listed_but_none_is_online() {
    check!()
        .with_type::<(ProbeResult, Vec<Label>, RunnerReserve)>()
        .for_each(|(probed, labels, reserve)| {
            let queue = FleetQueue {
                jobs: &[],
                labels: &[],
            };
            let pool = PoolName::from("a");
            let free =
                FreeFleet::count_free(&pool, probed, labels, *reserve, queue);
            let listed = match probed {
                ProbeResult::Runners(runners) => !runners.is_empty(),
                ProbeResult::Unavailable => false,
            };
            assert_eq!(free.is_offline(), listed && free.census.online == 0);
        });
}
