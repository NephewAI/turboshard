//! This module checks the steps that run in the background and the steps that
//! wait for them or cancel them.

use std::time::{Duration, Instant};

use rstest::rstest;

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::ConditionStatus::Success;
use crate::{PostResult, SetupRecipe, StopGraces};

/// A shell function that polls for a file and fails after five seconds.
const WAIT_FOR: &str = concat!(
    "wait_for() { for _ in $(seq 500); do [ -f \"$1\" ] && return; ",
    "sleep 0.01; done; echo \"TIMEOUT $1\"; exit 1; }\n"
);

/// A script that leaves its process id and exits.
const LEAVES_PID: &str = "echo $$ > pid.new && mv pid.new pid";

/// A script that waits until the process of [`LEAVES_PID`] has exited.
const WAIT_FOR_EXIT: &str = concat!(
    "wait_for pid\n",
    "while kill -0 \"$(cat pid)\" 2>/dev/null; do sleep 0.01; done"
);

/// Writes a `bash` step with the extra keys and the lines of its script.
fn bash_step(keys: &str, script: &str) -> String {
    let body: String = script
        .lines()
        .map(|line| ["    ", line, "\n"].concat())
        .collect();
    format!("- shell: bash\n{keys}  run: |\n{body}")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_background_step_runs_while_the_next_steps_run() {
    let repo = TestRepo::new().unwrap();
    let bg = format!("{WAIT_FOR}touch bg-up\nwait_for fg-up\necho BG saw fg");
    let fg = format!("{WAIT_FOR}wait_for bg-up\ntouch fg-up\necho FG saw bg");
    let steps = [
        bash_step("  id: bg\n  background: true\n", &bg),
        bash_step("", &fg),
        String::from("- wait: bg\n"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("o", &steps);
    let running = repo.start_setups(vec![setup], &["o"]);
    running.wait_for(&pick_caps(&["o"])).await.unwrap();
    let printed = repo.printed_output();
    assert!(printed.contains("BG saw fg"), "{printed}");
    assert!(printed.contains("FG saw bg"), "{printed}");
}

#[rstest]
#[case::wait_one("- wait: b\n", "AFTER [1] [1]")]
#[case::wait_list("- wait: [b, c]\n", "AFTER [1] [1]")]
#[case::wait_all("- wait-all:\n", "AFTER [1] [1]")]
#[case::wait_all_true("- wait-all: true\n", "AFTER [1] [1]")]
#[case::wait_for_another("- wait: c\n", "AFTER [] []")]
#[case::wait_for_nothing("- wait: ghost\n", "AFTER [] []")]
#[tokio::test(flavor = "multi_thread")]
async fn a_background_step_shows_its_results_only_after_a_wait_for_it(
    #[case] waiter: &str,
    #[case] after: &str,
) {
    let repo = TestRepo::new().unwrap();
    let write =
        "echo \"v=1\" >> \"$GITHUB_OUTPUT\"\necho \"K=1\" >> \"$GITHUB_ENV\"";
    let before = "echo \"BEFORE [${{ steps.b.outputs.v }}] [${{ env.K }}]\"";
    let later = "echo \"AFTER [${{ steps.b.outputs.v }}] [${{ env.K }}]\"";
    let steps = [
        bash_step("  id: b\n  background: true\n", write),
        bash_step("  id: c\n  background: true\n", "true"),
        bash_step("", before),
        waiter.to_owned(),
        bash_step("", later),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("w", &steps);
    let running = repo.start_setups(vec![setup], &["w"]);
    running.wait_for(&pick_caps(&["w"])).await.unwrap();
    assert_eq!(repo.printed_lines("BEFORE "), ["BEFORE [] []"]);
    assert_eq!(repo.printed_lines("AFTER "), [after]);
}

#[rstest]
#[case::explicit_wait("", "- wait: b\n", true, false)]
#[case::implicit_wait("", "", true, false)]
#[case::tolerated("  continue-on-error: true\n", "- wait: b\n", false, true)]
#[case::tolerated_without_a_wait(
    "  continue-on-error: true\n",
    "",
    false,
    true
)]
#[case::skipped("  if: false\n", "- wait: b\n", false, false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_background_step_fails_the_setup_at_its_wait(
    #[case] keys: &str,
    #[case] waiter: &str,
    #[case] fails: bool,
    #[case] says_ignored: bool,
) {
    let repo = TestRepo::new().unwrap();
    let steps = [
        bash_step(
            &format!("  id: b\n  background: true\n{keys}"),
            "echo BG ran; exit 1",
        ),
        bash_step("", "echo MID"),
        waiter.to_owned(),
        bash_step("", "echo AFTER"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("f", &steps);
    let running = repo.start_setups(vec![setup], &["f"]);
    let waited = running.wait_for(&pick_caps(&["f"])).await;
    let printed = repo.printed_output();
    assert_eq!(waited.is_err(), fails, "{printed}");
    assert!(printed.contains("MID"), "{printed}");
    assert_eq!(printed.contains("AFTER"), !fails || waiter.is_empty());
    assert_eq!(printed.contains("ignored: "), says_ignored, "{printed}");
}

#[rstest]
#[case::signalled(
    ": > up\nexec sleep 30",
    "wait_for up",
    "OUT cancelled/cancelled",
    false
)]
#[case::cleaning_up(
    "trap 'echo CLEANED; exit 0' INT\n: > up\nwhile :; do sleep 0.05; done",
    "wait_for up",
    "OUT cancelled/cancelled",
    true
)]
#[case::already_finished(
    LEAVES_PID,
    WAIT_FOR_EXIT,
    "OUT success/success",
    false
)]
#[tokio::test(flavor = "multi_thread")]
async fn cancel_stops_the_process_of_a_background_step(
    #[case] script: &str,
    #[case] ready: &str,
    #[case] outcome: &str,
    #[case] cleaned: bool,
) {
    let repo = TestRepo::new().unwrap();
    // `up` comes from a builtin so that no forked child can miss the SIGINT.
    let report =
        "echo \"OUT ${{ steps.s.outcome }}/${{ steps.s.conclusion }}\"";
    let steps = [
        bash_step("  id: s\n  background: true\n", script),
        bash_step("", &format!("{WAIT_FOR}{ready}")),
        String::from("- cancel: s\n"),
        bash_step("  if: always()\n", report),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("c", &steps);
    let began = Instant::now();
    let running = repo.start_setups(vec![setup], &["c"]);
    running.wait_for(&pick_caps(&["c"])).await.unwrap();
    let printed = repo.printed_output();
    assert!(began.elapsed() < Duration::from_secs(7), "{printed}");
    assert_eq!(repo.printed_lines("OUT "), [outcome]);
    assert_eq!(printed.contains("CLEANED"), cleaned, "{printed}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_that_failed_before_its_cancel_still_fails_the_setup() {
    let repo = TestRepo::new().unwrap();
    let steps = [
        bash_step(
            "  id: s\n  background: true\n",
            &format!("{LEAVES_PID}\nexit 1"),
        ),
        // The cancel must come after the step has exited, not just started.
        bash_step("", &format!("{WAIT_FOR}{WAIT_FOR_EXIT}")),
        String::from("- cancel: s\n"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("x", &steps);
    let running = repo.start_setups(vec![setup], &["x"]);
    let waited = running.wait_for(&pick_caps(&["x"])).await;
    assert!(waited.is_err(), "{}", repo.printed_output());
}

/// A script that waits until ten steps hold a slot, so that the next step
/// can only wait for one.
const ALL_TEN_HELD: &str = concat!(
    "for _ in $(seq 500); do\n",
    "  [ \"$(ls held-* 2>/dev/null | wc -l)\" -ge 10 ] && exit 0\n",
    "  sleep 0.01\n",
    "done\n",
    "echo TIMEOUT; exit 1"
);

#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_stops_a_step_that_still_waits_for_one_of_the_ten_slots() {
    let repo = TestRepo::new().unwrap();
    let hold = format!("{WAIT_FOR}touch held-$$\nwait_for release\necho HELD");
    let ten = bash_step("  background: true\n", &hold).repeat(10);
    let all_held = bash_step("", ALL_TEN_HELD);
    let queued = bash_step("  id: q\n  background: true\n", "echo QUEUED ran");
    let report = "echo \"OUT ${{ steps.q.outcome }}\"";
    let steps = [
        ten,
        all_held,
        queued,
        String::from("- cancel: q\n"),
        bash_step("  if: always()\n", report),
        bash_step("", "touch release"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("y", &steps);
    let running = repo.start_setups(vec![setup], &["y"]);
    running.wait_for(&pick_caps(&["y"])).await.unwrap();
    let printed = repo.printed_output();
    assert_eq!(repo.printed_lines("OUT "), ["OUT cancelled"], "{printed}");
    assert!(!printed.contains("QUEUED ran"), "{printed}");
}

#[tokio::test(flavor = "multi_thread")]
async fn cancel_kills_a_process_that_ignores_the_signals_after_the_graces() {
    let repo = TestRepo::new().unwrap();
    let stubborn = "trap '' INT TERM\n: > up\nexec sleep 30";
    let steps = [
        bash_step("  id: s\n  background: true\n", stubborn),
        bash_step("", &format!("{WAIT_FOR}wait_for up")),
        String::from("- cancel: s\n"),
    ]
    .concat();
    let graces = StopGraces {
        interrupt: Duration::from_millis(100),
        terminate: Duration::from_millis(100),
    };
    let scene = SceneBuilder::from_repo(&repo).with_graces(graces);
    let setups = vec![SetupRecipe::from_steps_yaml("k", &steps)];
    let contexts = scene.build_contexts().unwrap();
    let began = Instant::now();
    let running = TestRepo::start_setups_with(setups, &["k"], contexts);
    running.wait_for(&pick_caps(&["k"])).await.unwrap();
    assert!(began.elapsed() < Duration::from_secs(7));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_setup_is_ready_only_when_its_background_steps_have_finished() {
    let repo = TestRepo::new().unwrap();
    let slow = format!("{WAIT_FOR}wait_for release\necho SLOW done");
    let steps = [
        bash_step("  background: true\n", &slow),
        bash_step("", "echo MAIN done"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("r", &steps);
    let running = repo.start_setups(vec![setup], &["r"]);
    let early = tokio::time::timeout(
        Duration::from_millis(300),
        running.wait_for(&pick_caps(&["r"])),
    )
    .await;
    assert!(early.is_err(), "the setup was ready before SLOW finished");
    repo.write_file("release", "").unwrap();
    running.wait_for(&pick_caps(&["r"])).await.unwrap();
    assert!(repo.printed_output().contains("SLOW done"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_background_step_that_a_post_step_cancels_does_not_hold_the_setup() {
    let repo = TestRepo::new().unwrap();
    let serve = "echo $$ > pid\n: > up\nexec sleep 30";
    let steps = [
        bash_step("  id: srv\n  background: true\n", serve),
        bash_step("", &format!("{WAIT_FOR}wait_for up")),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("d", &steps)
        .with_post_yaml("- cancel: srv\n");
    let began = Instant::now();
    let running = repo.start_setups(vec![setup], &["d"]);
    running.wait_for(&pick_caps(&["d"])).await.unwrap();
    let outcomes = running.finish_posts(Success).await;
    assert!(began.elapsed() < Duration::from_secs(7));
    assert!(outcomes.iter().all(|o| o.result == PostResult::Succeeded));
    let pid = repo.read_file("pid");
    let alive = tokio::process::Command::new("kill")
        .args(["-0", pid.trim()])
        .status()
        .await
        .unwrap();
    assert!(!alive.success(), "the cancelled server still runs");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_background_actions_post_step_sees_later_exports() {
    let repo = TestRepo::new().unwrap();
    let js = concat!(
        "if (process.env.STATE_r) {\n",
        "  console.log('POST ' + process.env.K);\n",
        "} else {\n",
        "  require('node:fs').appendFileSync(process.env.GITHUB_STATE, ",
        "'r=1\\n');\n",
        "}\n"
    );
    let yaml = "name: p\nruns:\n  using: node24\n  main: i.js\n  post: i.js\n";
    repo.write_file(".github/actions/p/action.yml", yaml)
        .unwrap();
    repo.write_file(".github/actions/p/i.js", js).unwrap();
    let steps = [
        String::from(
            "- id: act\n  uses: ./.github/actions/p\n  background: true\n",
        ),
        bash_step("", "echo \"K=late\" >> \"$GITHUB_ENV\""),
        String::from("- wait: act\n"),
    ]
    .concat();
    let setup = SetupRecipe::from_steps_yaml("e", &steps);
    let running = repo.run_ready(vec![setup], &["e"]).await;
    running.finish_posts(Success).await;
    assert_eq!(repo.printed_lines("POST "), ["POST late"]);
}

/// Indents the lines of a step by two spaces, to sit inside a `parallel` list.
fn indent_step(step: &str) -> String {
    step.lines()
        .map(|line| ["  ", line, "\n"].concat())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_parallel_group_runs_its_steps_together_and_waits_for_them() {
    let repo = TestRepo::new().unwrap();
    let action = concat!(
        "runs:\n  using: composite\n  steps:\n",
        "  - run: echo GROUP ACTION\n    shell: bash\n"
    );
    repo.write_file(".github/actions/g/action.yml", action)
        .unwrap();
    let first = format!("{WAIT_FOR}touch a-up\nwait_for b-up\necho A saw B");
    let second = format!("{WAIT_FOR}touch b-up\nwait_for a-up\necho B saw A");
    let write = "echo \"v=1\" >> \"$GITHUB_OUTPUT\"";
    let group = [
        indent_step(&bash_step("  id: a\n", &first)),
        indent_step(&bash_step("  id: b\n", &second)),
        indent_step(&bash_step("  id: c\n", write)),
        indent_step("- uses: ./.github/actions/g\n"),
    ]
    .concat();
    let after = "echo \"AFTER [${{ steps.c.outputs.v }}]\"";
    let steps =
        [format!("- parallel:\n{group}"), bash_step("", after)].concat();
    let setup = SetupRecipe::from_steps_yaml("p", &steps);
    let running = repo.start_setups(vec![setup], &["p"]);
    running.wait_for(&pick_caps(&["p"])).await.unwrap();
    let printed = repo.printed_output();
    assert!(printed.contains("A saw B"), "{printed}");
    assert!(printed.contains("B saw A"), "{printed}");
    assert!(printed.contains("GROUP ACTION"), "{printed}");
    assert_eq!(repo.printed_lines("AFTER "), ["AFTER [1]"], "{printed}");
}

#[rstest]
#[case::inner_fails("", true, false)]
#[case::inner_tolerated("    continue-on-error: true\n", false, true)]
#[case::inner_skipped("    if: false\n", false, false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_parallel_group_fails_the_setup_at_its_end_unless_tolerated(
    #[case] keys: &str,
    #[case] fails: bool,
    #[case] says_ignored: bool,
) {
    let repo = TestRepo::new().unwrap();
    let group = format!(
        concat!(
            "- parallel:\n  - run: echo OK\n    shell: bash\n",
            "  - run: exit 1\n    shell: bash\n{}"
        ),
        keys
    );
    let steps = [group, bash_step("", "echo AFTER")].concat();
    let setup = SetupRecipe::from_steps_yaml("q", &steps);
    let running = repo.start_setups(vec![setup], &["q"]);
    let waited = running.wait_for(&pick_caps(&["q"])).await;
    let printed = repo.printed_output();
    assert_eq!(waited.is_err(), fails, "{printed}");
    assert_eq!(printed.contains("AFTER"), !fails, "{printed}");
    assert_eq!(printed.contains("ignored: "), says_ignored, "{printed}");
}
