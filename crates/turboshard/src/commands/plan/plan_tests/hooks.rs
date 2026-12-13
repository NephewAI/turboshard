//! Plan hooks: the steps that decide, defer or pass values on while the plan
//! hashes.

use rstest::rstest;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use super::helpers::plan_workspaces::{
    FREE, FleetPlace, PlanCase, PlanSetup, Queue, Reply, SINGLE,
};
use crate::commands::commands_tests::helpers::run_case_on_runtime;

const PLANNED: &[&str] = &["p0#build", "p0#test"];

/// How long after the plan starts that the plan to defer to is stored.
const LATE: Duration = Duration::from_millis(1200);

/// Gives the script that appends each `key=value` line to `GITHUB_OUTPUT`.
fn writes(lines: &[&str]) -> String {
    let echo = |line: &&str| format!("echo '{line}' >> \"$GITHUB_OUTPUT\"");
    lines.iter().map(echo).collect::<Vec<_>>().join("\n")
}

/// Writes a config whose `queue` hook runs `script`.
fn write_hook(case: &PlanCase, script: &str) {
    write_hooks(case, &[("queue", script)]);
}

/// Writes a config with one hook for each name and script.
fn write_hooks(case: &PlanCase, hooks: &[(&str, &str)]) {
    case.write_config(&hooks_config(hooks));
}

/// Writes a config whose `queue` hook runs `script`, with `seconds` as its
/// `defer-wait-seconds`.
fn write_waiting_hook(case: &PlanCase, seconds: u64, script: &str) {
    let config = hooks_config(&[("queue", script)]);
    case.write_config(&format!("defer-wait-seconds: {seconds}\n{config}"));
}

/// Gives the `plan-hooks` text with one hook for each name and script.
fn hooks_config(hooks: &[(&str, &str)]) -> String {
    let mut config = String::from("plan-hooks:\n");
    for (name, script) in hooks {
        let body = script.replace('\n', "\n          ");
        writeln!(
            config,
            "  {name}:\n    steps:\n      - run: |\n          {body}"
        )
        .expect("write to a string");
    }
    config
}

#[rstest]
#[case::skip_plans_nothing(
    &["skip=covered by the queue"],
    &[],
    &[("skipped", "covered by the queue")]
)]
#[case::defer_plans_nothing(
    &["defer=the PR below still runs"],
    &[],
    &[("deferred", "the PR below still runs")]
)]
#[case::an_empty_decision_is_unset(
    &["skip=", "defer="],
    PLANNED,
    &[]
)]
#[case::other_keys_pass_through(
    &["lane=fast", "base=abc"],
    PLANNED,
    &[("lane", "fast"), ("base", "abc")]
)]
#[case::skip_still_passes_other_keys_through(
    &["skip=x", "lane=fast"],
    &[],
    &[("skipped", "x"), ("lane", "fast")]
)]
#[case::a_later_write_wins(
    &["lane=slow", "lane=fast"],
    PLANNED,
    &[("lane", "fast")]
)]
fn a_hooks_outputs_decide_the_plan_or_pass_through(
    #[case] written: &[&str],
    #[case] planned: &[&str],
    #[case] outputs: &[(&str, &str)],
) {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, &writes(written));
    let outcome = case.plan(&PlanSetup::for_run(1));
    assert_eq!(outcome.planned_ids(), planned);
    assert_eq!(outcome.output("empty"), planned.is_empty().to_string());
    for (name, value) in outputs {
        assert_eq!(outcome.output(name), *value);
    }
    if planned.is_empty() {
        assert_eq!(outcome.output("matrices"), "{}");
        assert_eq!(outcome.output("tasks"), "0");
        assert!(outcome.file.is_null());
    }
}

#[test]
fn the_union_of_every_steps_outputs_is_the_hooks() {
    let case = PlanCase::open(&SINGLE);
    case.write_config(concat!(
        "plan-hooks:\n  queue:\n    steps:\n",
        "      - { id: a, run: 'echo one=1 >> \"$GITHUB_OUTPUT\"' }\n",
        "      - run: 'echo two=${{ steps.a.outputs.one }}2 \
         >> \"$GITHUB_OUTPUT\"'\n",
    ));
    let outcome = case.plan(&PlanSetup::for_run(1));
    assert_eq!(outcome.output("one"), "1");
    assert_eq!(outcome.output("two"), "12");
}

#[rstest]
#[case::fail_stops_with_its_reason(
    &["fail=the PR below failed"],
    "the PR below failed"
)]
#[case::fail_beats_skip(
    &["skip=x", "fail=nope"],
    "nope"
)]
#[case::a_plan_output_name_is_reserved(
    &["tasks=7"],
    "`tasks` is an output of the plan"
)]
#[case::defer_to_must_be_a_run_id(
    &["defer-to=soon"],
    "`defer-to`"
)]
fn a_hook_that_fails_or_misleads_fails_the_plan(
    #[case] written: &[&str],
    #[case] said: &str,
) {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, &writes(written));
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(
        format!("{:#}", failure.report).contains(said),
        "{failure:?}"
    );
}

#[test]
fn a_failing_hook_step_fails_the_plan() {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, "exit 3");
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(format!("{:#}", failure.report).contains("plan hook `queue`"));
}

#[test]
fn hooks_report_how_long_they_took_and_run_their_post_steps() {
    let case = PlanCase::open(&SINGLE);
    let marker = case.write_temp("seed", "").with_file_name("posted");
    case.write_config(&format!(
        "plan-hooks:\n  queue:\n    steps:\n      - run: 'true'\n    \
         post:\n      - run: 'touch {}'\n",
        marker.display()
    ));
    let outcome = case.plan(&PlanSetup::for_run(1));
    assert!(marker.exists());
    assert!(outcome.phases.contains("ran plan hook `queue` in "));
}

#[test]
fn a_failed_plan_still_runs_the_post_steps() {
    let case = PlanCase::open(&SINGLE);
    let marker = case.write_temp("seed", "").with_file_name("posted");
    case.write_config(&format!(
        "plan-hooks:\n  queue:\n    steps:\n      - run: 'echo fail=no >> \
         \"$GITHUB_OUTPUT\"'\n    post:\n      - run: 'touch {}'\n",
        marker.display()
    ));
    case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(marker.exists());
}

#[test]
fn a_hook_runs_while_the_plan_hashes_and_looks_things_up() {
    let case = PlanCase::open(&SINGLE);
    case.plan(&PlanSetup::for_run(3001));
    case.serve_recent_after(&[3001], Duration::from_millis(1500));
    let started = Instant::now();
    case.plan(&PlanSetup::for_run(3002));
    let baseline = started.elapsed();
    write_hook(&case, "sleep 1.5");
    let started = Instant::now();
    case.plan(&PlanSetup::for_run(3003));
    let hooked = started.elapsed();
    assert!(
        hooked < baseline + Duration::from_millis(900),
        "{hooked:?} against {baseline:?}"
    );
}

#[test]
fn hooks_run_at_the_same_time_as_each_other() {
    let case = PlanCase::open(&SINGLE);
    let dir = case.write_temp("seed", "").parent().unwrap().to_path_buf();
    let meet = |mine: &str, other: &str| {
        format!(
            "touch {d}/{mine}\nfor _ in $(seq 100); do [ -e {d}/{other} ] && \
             exit 0; sleep 0.05; done\nexit 1",
            d = dir.display()
        )
    };
    write_hooks(&case, &[("a", &meet("a", "b")), ("b", &meet("b", "a"))]);
    case.plan(&PlanSetup::for_run(1));
}

#[test]
fn a_hook_names_the_run_to_defer_to_and_the_plan_waits_for_its_stored_plan() {
    let case = PlanCase::open(&SINGLE);
    let earlier = case.plan(&PlanSetup::for_run(4001));
    case.serve_run(4005);
    write_waiting_hook(&case, 10, &writes(&["defer-to=4005"]));
    let started = Instant::now();
    let second = std::thread::scope(|scope| {
        scope.spawn(|| {
            run_case_on_runtime(async {
                let never = std::future::pending::<()>();
                tokio::time::timeout(LATE, never).await.ok()
            })
            .expect("a runtime");
            case.store_plan(4005, &earlier.file);
        });
        case.plan(&PlanSetup::for_run(4002))
    });
    assert!(started.elapsed() >= LATE);
    assert_eq!(second.deferred_ids(), PLANNED);
    assert!(second.planned_ids().is_empty());
    assert_eq!(second.matrix_ids("left"), PLANNED);
}

#[rstest]
#[case::the_same_run_as_the_input("4005", true)]
#[case::another_run_than_the_input("4006", false)]
fn a_hook_and_the_defer_to_input_must_agree(
    #[case] input: &str,
    #[case] agrees: bool,
) {
    let case = PlanCase::open(&SINGLE);
    let earlier = case.plan(&PlanSetup::for_run(4001));
    case.store_plan(4005, &earlier.file);
    case.serve_run(4005);
    write_hook(&case, &writes(&["defer-to=4005"]));
    let setup = PlanSetup::for_run(4002).with_input("defer-to", input);
    let planned = case.attempt_plan(&setup);
    assert_eq!(planned.is_ok(), agrees);
    if let Err(failure) = planned {
        assert!(format!("{:#}", failure.report).contains("4006"));
    }
}

#[test]
fn a_hook_provides_the_token_that_a_fleets_probe_waits_for() {
    let case = PlanCase::open(&SINGLE);
    case.write(
        ".github/turboshard.yml",
        concat!(
            "tasks: [build, test]\npools:\n  box: { runs-on: x }\n  f0:\n    ",
            "runs-on: label-0\n    capacity:\n      runner-group: Default\n",
            "      labels: [x]\n      token-from: queue.token\n",
            "plan-hooks:\n  queue:\n    steps:\n      - run: |\n          ",
            "sleep 0.5\n          echo token=tok-0 >> \"$GITHUB_OUTPUT\"\n",
        ),
    );
    case.serve_queue(&Queue::Jobs(&[]));
    case.serve_fleet(FleetPlace::Group, "run-token", &Reply::Runners(&[]));
    case.serve_fleet(FleetPlace::Group, "tok-0", &Reply::Runners(&[FREE; 2]));
    let outcome = case.plan(&PlanSetup::for_run(5001));
    let pools = outcome.file["pools"].as_array().expect("pools");
    let pool = pools.iter().find(|pool| pool["name"] == "f0");
    assert_eq!(pool.map(|pool| pool["free"].as_u64()), Some(Some(2)));
}

#[test]
fn a_skip_does_not_wait_for_the_lookups() {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, &writes(&["skip=x"]));
    case.serve_recent_after(&[3001], Duration::from_secs(4));
    let started = Instant::now();
    case.plan(&PlanSetup::for_run(1));
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[test]
fn a_skip_that_comes_after_the_hashing_still_plans_nothing() {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, "sleep 1\necho 'skip=late' >> \"$GITHUB_OUTPUT\"");
    let outcome = case.plan(&PlanSetup::for_run(1));
    assert_eq!(outcome.output("skipped"), "late");
    assert!(outcome.file.is_null());
}

#[rstest]
#[case::the_hook_wrote_another_output(&["other=1"], true)]
#[case::the_hook_failed(&[], false)]
fn a_probe_whose_hook_gives_no_token_uses_the_runs_or_the_plan_fails(
    #[case] written: &[&str],
    #[case] planned: bool,
) {
    let case = PlanCase::open(&SINGLE);
    let script = if written.is_empty() {
        String::from("exit 1")
    } else {
        writes(written)
    };
    let body = script.replace('\n', "\n          ");
    case.write(
        ".github/turboshard.yml",
        &format!(
            "tasks: [build, test]\npools:\n  f0:\n    runs-on: label-0\n    \
             capacity:\n      runner-group: Default\n      labels: [x]\n      \
             token-from: queue.token\nplan-hooks:\n  queue:\n    steps:\n      \
             - run: |\n          {body}\n"
        ),
    );
    case.serve_queue(&Queue::Jobs(&[]));
    case.serve_fleet(FleetPlace::Group, "run-token", &Reply::Runners(&[FREE]));
    let attempt = case.attempt_plan(&PlanSetup::for_run(5002));
    assert_eq!(attempt.is_ok(), planned);
}

#[rstest]
#[case::an_unsupported_step(
    "  queue:\n    steps:\n      - run: x\n        background: maybe\n",
    "queue"
)]
#[case::a_step_id_two_hooks_share(
    "  a:\n    steps:\n      - { id: same, run: x }\n  b:\n    steps:\n      \
     - { id: same, run: x }\n",
    "same"
)]
fn a_hook_the_checks_refuse_fails_the_plan_at_its_place_in_the_config(
    #[case] hooks: &str,
    #[case] said: &str,
) {
    let case = PlanCase::open(&SINGLE);
    case.write_config(&format!("plan-hooks:\n{hooks}"));
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(
        format!("{:?}", failure.report).contains(said),
        "{failure:?}"
    );
}

#[test]
fn a_duplicate_step_id_is_placed_at_its_step() {
    let case = PlanCase::open(&SINGLE);
    case.write_config(
        "plan-hooks:\n  a:\n    steps:\n      - { id: same, run: x }\n  \
         b:\n    steps:\n      - { id: same, run: x }\n",
    );
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(failure.place().is_some(), "{failure:?}");
}

#[test]
fn an_event_file_that_is_no_json_fails_the_plan_before_the_hooks_start() {
    let case = PlanCase::open(&SINGLE);
    let path = case.write_temp("event.json", "not json");
    let setup = PlanSetup::for_run(1)
        .with_variable("GITHUB_EVENT_PATH", &path.display().to_string());
    let failure = case.attempt_plan(&setup).unwrap_err();
    assert!(format!("{:#}", failure.report).contains("plan hooks' contexts"));
}

#[test]
fn a_post_step_that_fails_only_warns() {
    let case = PlanCase::open(&SINGLE);
    case.write_config(
        "plan-hooks:\n  queue:\n    steps:\n      - run: 'true'\n    \
         post:\n      - run: exit 1\n",
    );
    case.plan(&PlanSetup::for_run(1));
}

#[rstest]
#[case::no_plan_ever_comes(None)]
#[case::the_stored_plan_is_no_plan(Some("not a plan"))]
fn a_run_a_hook_defers_to_that_stores_no_usable_plan_leaves_nothing_out(
    #[case] stored: Option<&str>,
) {
    let case = PlanCase::open(&SINGLE);
    case.serve_run(4005);
    if let Some(text) = stored {
        case.store_plan(4005, &text);
    }
    write_waiting_hook(&case, 1, &writes(&["defer-to=4005"]));
    let outcome = case.plan(&PlanSetup::for_run(4002));
    assert!(outcome.deferred_ids().is_empty());
    assert_eq!(outcome.planned_ids(), PLANNED);
}

#[test]
fn a_plan_stored_after_the_plan_is_not_waited_for_by_default() {
    let case = PlanCase::open(&SINGLE);
    let earlier = case.plan(&PlanSetup::for_run(4001));
    case.serve_run(4005);
    write_hook(&case, &writes(&["defer-to=4005"]));
    let started = Instant::now();
    let outcome = case.plan(&PlanSetup::for_run(4002));
    case.store_plan(4005, &earlier.file);
    assert!(started.elapsed() < Duration::from_secs(60));
    assert!(outcome.deferred_ids().is_empty());
    assert_eq!(outcome.planned_ids(), PLANNED);
}

#[test]
fn an_overlay_that_cannot_render_fails_the_plan() {
    let case = PlanCase::open(&SINGLE);
    case.write_config("overlays:\n  n: { except: '{skip}', set: { A: b } }\n");
    let setup = PlanSetup::for_run(1).with_input("vars", "skip=no task");
    assert!(case.attempt_plan(&setup).is_err());
}
