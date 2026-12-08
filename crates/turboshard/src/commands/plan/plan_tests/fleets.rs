//! Fixed fleets: the free runners that GitHub reports for each fleet and its
//! token.

use std::time::{Duration, Instant};

use rstest::rstest;

use super::helpers::plan_workspaces::{
    FREE, Fleet, PlanCase, Reply, Runner, SINGLE,
    Token::{Own, Run, Unset},
};

const BUSY: Runner = Runner { busy: true, ..FREE };
const OFFLINE: Runner = Runner {
    status: "offline",
    ..FREE
};
const UNLABELLED: Runner = Runner { label: "y", ..FREE };

const THREE_FREE: Reply = Reply::Runners(&[FREE, FREE, FREE]);

#[rstest]
#[case::counts_idle_online_labelled(
    THREE_FREE, &[Fleet::repository(Run, 0)], &[3], 0
)]
#[case::skips_busy_offline_and_unlabelled(
    Reply::Runners(&[FREE, BUSY, OFFLINE, UNLABELLED]),
    &[Fleet::repository(Run, 0)],
    &[1],
    0
)]
#[case::leaves_the_reserve_unclaimed(
    THREE_FREE, &[Fleet::group(Run, 2)], &[1], 0
)]
#[case::reserve_larger_than_the_free_runners(
    THREE_FREE, &[Fleet::repository(Run, 5), Fleet::group(Run, 3)], &[0, 0], 0
)]
#[case::own_token_sees_its_own_runners(
    Reply::Runners(&[]),
    &[Fleet::group(Own(Reply::Runners(&[FREE, FREE])), 0)],
    &[2],
    0
)]
#[case::unset_token_falls_back_to_the_run_token(
    THREE_FREE, &[Fleet::repository(Unset, 0)], &[3], 0
)]
#[case::refused_probe_counts_nothing(
    THREE_FREE, &[Fleet::repository(Own(Reply::Refused), 0)], &[0], 0
)]
#[case::slow_probe_is_given_up_on(
    Reply::Slow, &[Fleet::repository(Run, 0)], &[0], 700
)]
fn a_fleet_counts_its_idle_labelled_runners_as_its_token_sees_them(
    #[case] run: Reply,
    #[case] fleets: &[Fleet],
    #[case] free: &[u16],
    #[case] min_wait_ms: u64,
) {
    let case = PlanCase::open(&SINGLE);
    let setup = case.serve_fleets(&run, fleets);
    let started = Instant::now();
    let outcome = case.plan(&setup);
    assert!(started.elapsed() >= Duration::from_millis(min_wait_ms));
    let pools = outcome.file["pools"].as_array().expect("pools");
    let counted: Vec<_> = pools
        .iter()
        .filter(|pool| pool["name"] != "box")
        .map(|pool| pool["free"].as_u64().expect("a free count"))
        .collect();
    assert_eq!(
        counted,
        free.iter().map(|n| u64::from(*n)).collect::<Vec<_>>()
    );
}
