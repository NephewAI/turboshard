//! Real processes run under the recorder, and the traces they leave.

mod helpers;
mod runners;

use rstest::rstest;
use turborepo_process::Command;

use self::helpers::{TracedRepository, TracedRun};
use crate::trace::link_read::{LinkBase, LinkRead};
use crate::trace::test_shim::TestShim;
use crate::trace::{Hazard, ShardTracing, TraceRecorder, TraceSettings};
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

/// The blob id git gives the text `hello` and a newline.
const HELLO_BLOB: &str = "ce013625030ba8dba906f756967f9e9ca394464a";

/// A Node script that reads a file, probes a missing one and lists a directory.
const NODE_SCRIPT: &str = "node -e \"const fs = require('fs'); \
    fs.readFileSync('src/a.txt'); fs.existsSync('src/missing.txt'); \
    fs.readdirSync('src')\"";

/// A script that runs the tool, which reads an input.
const TOOL: &str = "#!/bin/sh\ncat src/in.txt > /dev/null\n";

/// Closes every inherited descriptor, puts a file of its own on the number the
/// shim keeps its log on, then makes a call the shim logs; the file must stay
/// empty.
const REUSE_SCRIPT: &str = "cat src/a.txt > /dev/null; \
    for f in /proc/$$/fd/*; do n=${f##*/}; \
    [ \"$n\" -gt 2 ] && eval \"exec $n>&-\"; done; \
    exec 600>mine.txt; [ -e src/b.txt ]; exec 600>&-; [ ! -s mine.txt ]";

#[rstest]
#[case::reads_a_file(
    &[("src/a.txt", "hello\n")],
    "cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::probes_a_missing_file(
    &[("src/a.txt", "x")],
    "test -e src/missing.txt; true",
    |run: &TracedRun| assert!(run.has_absent("src/missing.txt")),
)]
#[case::lists_a_directory(
    &[("src/a.txt", "x"), ("src/b.txt", "y")],
    "ls src > /dev/null",
    |run: &TracedRun| {
        let names = run.list_names("src");
        assert_eq!(names, Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::runs_a_child_binary(
    &[("scripts/tool.sh", TOOL), ("src/in.txt", "x")],
    "./scripts/tool.sh",
    |run: &TracedRun| {
        assert!(run.has_run("scripts/tool.sh"));
        assert!(run.has_read("src/in.txt"));
    },
)]
#[case::node_reads_probes_and_lists(
    &[("src/a.txt", "hello\n"), ("src/b.txt", "y")],
    NODE_SCRIPT,
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
        assert!(run.has_absent("src/missing.txt"));
        assert_eq!(run.list_names("src"), Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::a_static_program_reads_a_file(
    &[("src/a.txt", "hello\n")],
    "static-busybox cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::a_static_program_lists_a_directory(
    &[("src/a.txt", "x"), ("src/b.txt", "y")],
    "static-busybox ls src > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.list_names("src"), Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::a_root_that_execs_a_static_program(
    &[("src/a.txt", "hello\n")],
    "exec static-busybox cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::a_child_drops_the_preload(
    &[("src/a.txt", "hello\n")],
    "env -u LD_PRELOAD cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::drops_a_file_the_task_made(
    &[("src/a.txt", "x")],
    "mkdir -p out; echo made > out/new.txt; cat out/new.txt > /dev/null",
    |run: &TracedRun| assert!(!run.has_read("out/new.txt")),
)]
#[case::keeps_system_files_apart(
    &[("src/a.txt", "x")],
    "cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        let mut paths = run.recorded.trace.paths.iter();
        assert!(paths.all(|path| !path.starts_with('/')));
    },
)]
fn a_task_leaves_the_trace_of_what_it_touched(
    #[case] files: &[(&str, &str)],
    #[case] script: &str,
    #[case] check: fn(&TracedRun),
) {
    let repository = TracedRepository::open(files, &[]);
    if script.starts_with("./") {
        repository.make_executable("scripts/tool.sh");
    }
    let run = repository.run_script(script);
    assert!(
        run.recorded.hazards.is_empty(),
        "{:?}",
        run.recorded.hazards
    );
    check(&run);
}

#[rstest]
#[case::a_tracked_file_is_overwritten(
    &[("src/tracked.txt", "one\n")], &["src/tracked.txt"],
    "echo two > src/tracked.txt",
    &[Hazard::WroteTracked("src/tracked.txt".to_owned())],
)]
#[case::an_untracked_file_is_written(
    &[("src/tracked.txt", "one\n")], &["src/tracked.txt"],
    "mkdir -p out; echo two > out/new.txt",
    &[],
)]
#[case::a_process_that_is_just_ending(
    &[], &[],
    "sleep 0.4 > /dev/null 2>&1 & sleep 0.2",
    &[],
)]
#[case::a_read_file_is_renamed_away_and_back(
    &[("src/a.txt", "one\n")], &[],
    "cat src/a.txt > /dev/null; mv src/a.txt src/b.txt; mv src/b.txt src/a.txt",
    &[],
)]
#[case::a_program_stays_single_threaded(
    &[], &[],
    "[ \"$(awk '/^Threads/ {print $2}' /proc/self/status)\" = 1 ]",
    &[],
)]
#[case::a_program_reuses_the_log_descriptor(
    &[("src/a.txt", "one\n"), ("src/b.txt", "two\n")], &[],
    REUSE_SCRIPT,
    &[],
)]
#[case::reads_the_history(
    &[("src/a.txt", "one\n")], &["src/a.txt"],
    "git log > /dev/null",
    &[Hazard::ReadHistory],
)]
#[case::the_task_fails(
    &[("src/a.txt", "one\n")], &[],
    "cat src/a.txt > /dev/null; exit 3",
    &[Hazard::TaskFailed],
)]
#[case::loads_a_package_that_no_lockfile_lists(
    &[(STORED_PROGRAM, "module.exports = 1;\n")], &[],
    "cat node_modules/.pnpm/x@1.0.0/node_modules/x/run.js > /dev/null",
    &[Hazard::UnansweredLink("pnpm-lock.yaml".to_owned())],
)]
fn a_trace_is_uploadable_only_without_hazards(
    #[case] files: &[(&str, &str)],
    #[case] tracked: &[&str],
    #[case] script: &str,
    #[case] wanted: &[Hazard],
) {
    let repository = TracedRepository::open(files, tracked);
    let run = repository.run_script(script);
    assert_eq!(run.recorded.hazards, wanted);
    assert_eq!(run.recorded.is_uploadable(), wanted.is_empty());
}

/// A program of an installed package.
const STORED_PROGRAM: &str = "node_modules/.pnpm/x@1.0.0/node_modules/x/run.js";

/// A lockfile whose `app` declares `tool`, of which there are two instances.
const TOOL_LOCKFILE: &str = "importers:
  app: {dependencies: {tool: {version: 1.0.0(p@1.0.0)}}}
  other: {dependencies: {tool: {version: 1.0.0(p@2.0.0)}}}
packages: {tool@1.0.0: {hasBin: true}}
snapshots: {tool@1.0.0(p@1.0.0): {}, tool@1.0.0(p@2.0.0): {}}
";
/// The program of the instance that `app` declares.
const TOOL_PROGRAM: &str =
    "node_modules/.pnpm/tool@1.0.0_p@1.0.0/node_modules/tool/run.js";

#[rstest]
#[case::through_its_link(
    "node app/node_modules/tool/run.js",
    LinkBase::Importer("app".to_owned()),
    "tool"
)]
#[case::through_its_launcher(
    "sh app/node_modules/.bin/tool",
    LinkBase::Importer("app".to_owned()),
    ".bin"
)]
#[case::by_its_path_in_the_store(
    "node node_modules/.pnpm/tool@1.0.0_p@1.0.0/node_modules/tool/run.js",
    LinkBase::WholeLockfile,
    "*"
)]
fn a_loaded_package_leaves_the_link_that_leads_to_it(
    #[case] script: &str,
    #[case] from: LinkBase,
    #[case] name: &str,
) {
    let launcher = format!("exec node {TOOL_PROGRAM}\n");
    let files = [
        ("pnpm-lock.yaml", TOOL_LOCKFILE),
        (TOOL_PROGRAM, "module.exports = 1;\n"),
        ("app/node_modules/.bin/tool", &*launcher),
    ];
    let repository = TracedRepository::open(&files, &[]);
    let store = "../../node_modules/.pnpm/tool@1.0.0_p@1.0.0";
    let target = format!("{store}/node_modules/tool");
    repository.link_file(&target, "app/node_modules/tool");
    let run = repository.run_script(script);
    let trace = &run.recorded.trace;
    assert!(run.recorded.is_uploadable(), "{:?}", run.recorded.hazards);
    let found = |link: &LinkRead| link.from == from && link.name == name;
    assert!(trace.links.iter().any(found), "{:?}", trace.links);
    let is_whole = |link: &LinkRead| link.from == LinkBase::WholeLockfile;
    let whole = trace.links.iter().any(is_whole);
    assert_eq!(whole, from == LinkBase::WholeLockfile);
    let inside = |path: &str| path.contains("node_modules");
    assert!(trace.read_files().all(|(path, _)| !inside(path)));
    assert!(trace.absent_paths().all(|path| !inside(path)));
    assert!(trace.listed_directories().all(|(path, _)| !inside(path)));
}

#[test]
fn a_task_that_creates_and_deletes_an_ignored_directory_stays_uploadable() {
    let files = [
        (".gitignore", "coverage/\n"),
        ("src/a.txt", "x\n"),
        ("pkg/keep.txt", "k\n"),
    ];
    let repository = TracedRepository::open(&files, &["src/a.txt"]);
    let run = repository.run_script(
        "ls pkg > /dev/null; mkdir -p pkg/coverage/.tmp; \
         ls pkg/coverage/.tmp > /dev/null; \
         cat pkg/coverage/.tmp/../../keep.txt > /dev/null; \
         rm -rf pkg/coverage",
    );
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.recorded.is_uploadable());
}

/// The hazard of a read below `directory`, which reports cut short.
fn read_outside(directory: &std::path::Path) -> Vec<Hazard> {
    let parts: Vec<_> = directory.iter().skip(1).take(4).collect();
    let cut: std::path::PathBuf = parts.into_iter().collect();
    vec![Hazard::ReadOutside(format!("/{}", cut.display()))]
}

#[rstest]
#[case::reads_a_file("cat @/.netrc", Some(".netrc"))]
#[case::lists_a_directory("ls @/.config", Some(".config"))]
#[case::checks_a_directory("test -d @/.config", None)]
#[case::misses_a_file("test ! -e @/.gitconfig", None)]
#[case::reads_a_file_it_wrote("echo x > @/.log; cat @/.log", None)]
#[case::lists_a_repository_it_made(
    "git init -q @/made; cd @/made; touch a; git add a; git ls-files",
    None
)]
#[case::reads_a_tools_own_state("cat @/.cache/node-compile-cache/a1", None)]
fn only_a_read_outside_the_repository_holds_the_trace_back(
    #[case] script: &str,
    #[case] read: Option<&str>,
) {
    let home = tempfile::tempdir().unwrap();
    for file in [
        ".netrc",
        ".config/tool.json",
        ".cache/node-compile-cache/a1",
    ] {
        TracedRepository::write_file(home.path(), file, "x\n");
    }
    let repository = TracedRepository::open(&[("src/a.txt", "x\n")], &[]);
    let script = script.replace('@', &home.path().display().to_string());
    let run = repository.run_script(&format!("( {script} ) > /dev/null"));
    let wanted = read.map(|below| read_outside(&home.path().join(below)));
    assert_eq!(run.recorded.hazards, wanted.unwrap_or_default());
}

#[rstest]
#[case::no_shim(None)]
#[case::a_missing_shim(Some(std::path::PathBuf::from(
    "/no/such/trace-shim.so"
)))]
fn a_recorder_without_a_shim_does_not_open(
    #[case] shim: Option<std::path::PathBuf>,
) {
    let dir = tempfile::tempdir().unwrap();
    let settings = TraceSettings {
        tasks: Vec::new(),
        run: RunId(1),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        shim,
        scratch: dir.path().to_path_buf(),
        tool_cache: None,
    };
    let finished = tokio::sync::mpsc::unbounded_channel().0;
    let tracing = ShardTracing { settings, finished };
    let opened = TraceRecorder::open_recorder(dir.path(), tracing);
    let reason = opened.expect_err("no recorder opens").to_string();
    assert_eq!(reason, "tracing is off: this platform has no preload shim");
}

#[test]
fn a_task_whose_log_directory_cannot_be_made_runs_without_a_trace() {
    let repository = TracedRepository::open(&[("src/a.txt", "x")], &[]);
    repository.remove_scratch();
    let command = repository.watch_command("true", &[]);
    let status = std::process::Command::from(command).status().unwrap();
    assert!(status.success());
    let task = "app#check".parse::<TaskKey>().unwrap();
    repository.recorder.finish_task(&task, true);
    assert!(repository.close_and_drain().is_empty());
}

#[test]
fn a_task_turbo_never_hashed_is_held_back() {
    let repository = TracedRepository::open(&[("src/a.txt", "x")], &[]);
    let mut command = Command::new("true");
    let task = "app#other".parse::<TaskKey>().unwrap();
    repository.recorder.watch_task(&task, &mut command);
    let status = std::process::Command::from(command).status().unwrap();
    repository.recorder.finish_task(&task, status.success());
    let traces = repository.close_and_drain();
    assert_eq!(traces.len(), 1);
    assert_eq!(traces[0].hazards, [Hazard::Unkeyed]);
}

#[test]
fn a_task_that_ends_after_the_recorder_closed_is_not_traced() {
    let repository = TracedRepository::open(&[("src/a.txt", "x")], &[]);
    let command = repository.watch_command("true", &[]);
    let status = std::process::Command::from(command).status().unwrap();
    assert!(repository.close_and_drain().is_empty());
    let task = "app#check".parse::<TaskKey>().unwrap();
    repository.recorder.finish_task(&task, status.success());
    assert!(repository.close_and_drain().is_empty());
}

/// Holds the shim's listener back between its fork and its signal handler.
const LATE_LISTENER: &str = r"
#include <linux/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>
int prctl(int option, unsigned long a, unsigned long b, unsigned long c,
          unsigned long d) {
  if (option == PR_SET_CHILD_SUBREAPER)
    usleep(100000);
  return (int)syscall(SYS_prctl, option, a, b, c, d);
}
";

#[test]
fn a_task_that_ends_before_its_listener_is_ready_still_ends() {
    let repository = TracedRepository::open(&[("src/a.txt", "x")], &[]);
    let program = "int main(void) { return 1; }\n";
    compile_in(repository.root(), program, "quick", &[]);
    let quick = repository.root().join("quick");
    let command = repository.watch_command(&quick.to_string_lossy(), &[]);
    let late = TestShim::compile_preload(LATE_LISTENER).unwrap();
    let shim = TestShim::build_test_shim().unwrap();
    let preload = std::env::join_paths([late.as_path(), shim]).unwrap();
    let status = std::process::Command::from(command)
        .env("LD_PRELOAD", preload)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
}

/// Reads a file, says so on `done`, then waits on `go` before it ends.
const PAUSED_SCRIPT: &str =
    "cat src/a.txt > /dev/null; echo read > done; read _ < go";

#[test]
fn an_input_another_process_changes_during_the_task_holds_the_trace_back() {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    repository.make_fifos(&["go", "done"]);
    let command = repository.watch_command("sh", &["-c", PAUSED_SCRIPT]);
    let task = std::thread::spawn(move || {
        std::process::Command::from(command)
            .output()
            .expect("the task runs")
    });
    assert_eq!(repository.read_fifo("done"), "read");
    repository.write_file_now("src/a.txt", "two\n");
    repository.write_fifo("go");
    let run = repository.finish_run(&task.join().expect("the task ends"));
    assert_eq!(
        run.recorded.hazards,
        [Hazard::InputChanged("src/a.txt".to_owned())]
    );
}

#[rstest]
#[case::the_tool_cache_is_named(true)]
#[case::the_tool_cache_is_not_named(false)]
fn a_read_under_the_runners_tool_cache_is_the_toolchains(#[case] named: bool) {
    let cache = tempfile::tempdir().unwrap();
    let tool = cache.path().join("node/bin/node");
    TracedRepository::write_file(cache.path(), "node/bin/node", "x");
    let repository = TracedRepository::open_with_tool_cache(
        &[("src/a.txt", "x")],
        named.then_some(cache.path()),
    );
    let run =
        repository.run_script(&format!("cat '{}' > /dev/null", tool.display()));
    let wanted = if named {
        Vec::new()
    } else {
        read_outside(&tool)
    };
    assert_eq!(run.recorded.hazards, wanted);
}

#[rstest]
#[case::in_a_package("cd pkg; git ls-files", &["pkg", "pkg/sub"])]
#[case::at_the_root("git ls-files", &["", "other", "pkg", "pkg/sub"])]
#[case::from_the_root_for_a_package(
    "git -C pkg ls-files",
    &["", "other", "pkg", "pkg/sub"]
)]
#[case::in_a_package_with_patterns(
    "cd pkg; git ls-files ':(exclude,attr:x)' '*.txt'",
    &["pkg", "pkg/sub"]
)]
#[case::in_a_package_for_another(
    "cd other; git -C ../pkg ls-files",
    &["", "other", "pkg", "pkg/sub"]
)]
#[case::in_a_package_with_a_path_out_of_it(
    "cd pkg; git ls-files ../other",
    &["", "other", "pkg", "pkg/sub"]
)]
#[case::in_a_package_from_the_top(
    "cd pkg; git ls-files :/",
    &["", "other", "pkg", "pkg/sub"]
)]
#[case::in_a_package_with_another_command(
    "cd pkg; git grep x",
    &["", "other", "pkg", "pkg/sub"]
)]
fn listing_tracked_files_records_what_git_tracks_below_where_it_started(
    #[case] script: &str,
    #[case] wanted: &[&str],
) {
    let files = ["pkg/a.txt", "pkg/sub/b.txt", "other/c.txt"];
    let written = files.map(|path| (path, "x\n"));
    let repository = TracedRepository::open(&written, &files);
    let run = repository.run_script(&format!("{script} > /dev/null"));
    let trace = &run.recorded.trace;
    let listed: Vec<&str> =
        trace.listed_directories().map(|(path, _)| path).collect();
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert_eq!(listed, wanted);
    assert_eq!(run.list_names("pkg"), Some(vec!["a.txt", "sub"]));
}

/// A program that asks for the type of a file it opened, naming no path.
const TYPE_SOURCE: &str = r#"
#define _GNU_SOURCE
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>
int main(void) {
  struct statx found;
  int file = open("src/a.txt", O_RDONLY);
  return (int)syscall(SYS_statx, file, "", AT_EMPTY_PATH, STATX_TYPE, &found);
}
"#;

#[test]
fn asking_about_an_open_file_is_no_blind_spot() {
    let files = [("src/a.txt", "x\n"), ("type.c", TYPE_SOURCE)];
    let repository = TracedRepository::open(&files, &[]);
    let run = repository.run_script("cc -o type type.c && ./type");
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.has_read("src/a.txt"));
}

/// A shared library with one function.
const LIBRARY: &str = "int answer(void) { return 42; }\n";

/// Compiles the C `text` into `output` below `root`, with the `flags`.
fn compile_in(
    root: &std::path::Path,
    text: &str,
    output: &str,
    flags: &[&str],
) {
    let source = root.join(format!("{output}.c"));
    std::fs::write(&source, text).unwrap();
    let built = std::process::Command::new("cc")
        .current_dir(root)
        .arg("-o")
        .arg(output)
        .arg(&source)
        .args(flags)
        .status()
        .unwrap();
    assert!(built.success());
}

#[rstest]
#[case::by_path("dlopen(\"./libanswer.so\", RTLD_NOW)", "-ldl")]
#[case::by_a_name_on_the_callers_run_path(
    "dlopen(\"libanswer.so\", RTLD_NOW)",
    "-ldl"
)]
#[case::by_the_loader("answer()", "-lanswer")]
fn a_library_loaded_from_the_repository_is_an_input(
    #[case] load: &str,
    #[case] linked: &str,
) {
    let repository = TracedRepository::open(&[], &[]);
    let root = repository.root();
    compile_in(root, LIBRARY, "libanswer.so", &["-shared", "-fPIC"]);
    let program = format!(
        "#include <dlfcn.h>\nint answer(void);\n\
         int main(void) {{ return !{load}; }}\n"
    );
    let flags = ["-Wl,--enable-new-dtags,-rpath,$ORIGIN", "-L.", linked];
    compile_in(root, &program, "loader", &flags);
    let run = repository.run_script("./loader");
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.has_read("libanswer.so"));
}

/// A function that opens a file without libc, so that no wrapper sees it.
const RAW_OPEN: &str = r#"
#include <fcntl.h>
#include <sys/syscall.h>
long raw_open(const char* path) {
#ifdef __x86_64__
  register long mode __asm__("r10") = 0;
  long result;
  __asm__ volatile("syscall" : "=a"(result)
                   : "a"(SYS_openat), "D"(AT_FDCWD), "S"(path), "d"(O_RDONLY),
                     "r"(mode)
                   : "rcx", "r11", "memory");
  return result;
#else
  register long number __asm__("x8") = SYS_openat;
  register long result __asm__("x0") = AT_FDCWD;
  register const char* name __asm__("x1") = path;
  register long flags __asm__("x2") = O_RDONLY;
  register long mode __asm__("x3") = 0;
  __asm__ volatile("svc 0" : "+r"(result)
                   : "r"(number), "r"(name), "r"(flags), "r"(mode) : "memory");
  return result;
#endif
}
"#;

/// Opens one file through libc and the next from the same buffer without it.
const RAW_CALLER: &str = r#"
#include <fcntl.h>
long raw_open(const char*);
int main(void) {
  char path[] = "src/b.txt";
  int first = open(path, O_RDONLY);
  path[4] = 'a';
  return first < 0 || raw_open(path) < 0;
}
"#;

#[test]
fn a_library_that_makes_its_own_calls_is_seen() {
    let files = [("src/a.txt", "one\n"), ("src/b.txt", "two\n")];
    let repository = TracedRepository::open(&files, &[]);
    let root = repository.root();
    compile_in(root, RAW_OPEN, "libraw.so", &["-shared", "-fPIC"]);
    let flags = ["-L.", "-lraw", "-Wl,-rpath,$ORIGIN"];
    compile_in(root, RAW_CALLER, "caller", &flags);
    let run = repository.run_script("./caller");
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.has_read("src/a.txt"));
    assert!(run.has_read("src/b.txt"));
}

#[test]
fn a_position_independent_static_program_is_seen() {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    let entry = "
        long raw_open(const char*);
        void _start(void) { raw_open(\"src/a.txt\"); __builtin_trap(); }";
    let program = format!("{RAW_OPEN}{entry}");
    let flags = ["-nostdlib", "-static-pie", "-fPIE", "-fno-stack-protector"];
    compile_in(repository.root(), &program, "pie", &flags);
    let run = repository.run_script("./pie; true");
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.has_read("src/a.txt"));
}

#[rstest]
#[case::by_esbuild("esbuild", "true", &["a.txt", "b.d"], true)]
#[case::by_esbuild_and_ls("esbuild", "ls src", &["a.txt", "b.d", "sub"], false)]
#[case::by_esbuild_and_git(
    "esbuild",
    "git ls-files src",
    &["a.txt", "b.d", "sub"],
    false
)]
#[case::by_another("esbuild-wrapper", "true", &["a.txt", "b.d", "sub"], false)]
fn a_directory_is_listed(
    #[case] program: &str,
    #[case] then: &str,
    #[case] names: &[&str],
    #[case] is_searched: bool,
) {
    let paths = ["src/a.txt", "src/b.d/x", "src/sub/x"];
    let repository = TracedRepository::open(&paths.map(|p| (p, "")), &paths);
    let entry = "
        long raw_open(const char*);
        void _start(void) { raw_open(\"src\"); __builtin_trap(); }";
    let opening = RAW_OPEN.replace("O_RDONLY", "O_DIRECTORY");
    let flags = ["-nostdlib", "-static-pie", "-fPIE", "-fno-stack-protector"];
    let source = format!("{opening}{entry}");
    compile_in(repository.root(), &source, program, &flags);
    let run = repository.run_script(&format!("./{program}; {then}"));
    let trace = &run.recorded.trace;
    let searched: Vec<_> = trace.searched_directories().collect();
    let mut listed = trace.listed_directories();
    let listed: Vec<_> = listed
        .find(|(path, _)| *path == "src")
        .into_iter()
        .collect();
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    let (found, other) = if is_searched {
        (searched, listed)
    } else {
        (listed, searched)
    };
    assert_eq!(found, vec![("src", names.to_vec())]);
    assert_eq!(other, Vec::new());
}

#[rstest]
#[case::a_pattern("glob_t g; return glob(\"src/*.txt\", 0, 0, &g);")]
#[case::a_word("wordexp_t w; return wordexp(\"src/*.txt\", &w, 0);")]
#[case::a_shell("return system(\"ls src > /dev/null\");")]
fn a_directory_listed_inside_libc_is_seen(#[case] body: &str) {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    let program = format!(
        "#include <glob.h>\n#include <stdlib.h>\n#include <wordexp.h>\n\
         int main(void) {{ {body} }}\n"
    );
    compile_in(repository.root(), &program, "lister", &[]);
    let run = repository.run_script("./lister");
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert_eq!(run.list_names("src"), Some(vec!["a.txt"]));
}

/// Starts the script it opened, by its descriptor.
const START_OPENED: &str = "#define _GNU_SOURCE
#include <fcntl.h>
#include <unistd.h>
extern char** environ;
int main(int count, char** arguments) {
  return fexecve(open(\"run\", O_RDONLY), arguments, environ);
}
";

#[rstest]
#[case::by_its_name("./run")]
#[case::by_a_descriptor("./start")]
fn every_interpreter_that_a_script_starts_is_an_input(#[case] script: &str) {
    let repository =
        TracedRepository::open(&[("run", ""), ("middle", "")], &[]);
    let root = repository.root();
    compile_in(root, "int main(void) { return 0; }\n", "tool", &[]);
    compile_in(root, START_OPENED, "start", &[]);
    for (script, starts) in [("run", "middle"), ("middle", "tool")] {
        let path = root.join(script);
        let line = format!("#!{}\n", root.join(starts).display());
        std::fs::write(&path, line).unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&path, mode).unwrap();
    }
    let run = repository.run_script(script);
    assert!(run.has_read("middle"));
    assert!(run.has_read("tool"));
}

#[rstest]
#[case::with_too_few_descriptors_for_its_log("ulimit -n 64; cat src/a.txt")]
#[case::that_traces_into_another_directory(
    "mkdir other; TURBOSHARD_TRACE_DIR=$PWD/other cat src/a.txt"
)]
#[case::that_traces_nothing("TURBOSHARD_TRACE_DIR= cat src/a.txt")]
#[case::by_the_working_directorys_link("cat /proc/self/cwd/src/a.txt")]
#[case::below_a_descriptor("exec 5< src; cat /dev/fd/5/a.txt")]
#[case::below_another_process("(cd src; cat /proc/$$/cwd/src/a.txt)")]
fn a_read_that_a_wrapper_cannot_log_is_seen(#[case] script: &str) {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    let run = repository.run_script(script);
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.has_read("src/a.txt"));
}

/// Looks for files whose lines fill the log to its limit of at most 8 KiB, then
/// lifts the limit and looks for one more.
const FULL_LOG_SCRIPT: &str = "trap '' XFSZ; ulimit -S -f 8; \
    long=$(printf %0200d 0); \
    for n in 1 2 3 4 5 6 7 8; do for m in 1 2 3 4 5 6 7 8; \
    do [ -e src/$n$m-$long ]; done; done; \
    ulimit -S -f unlimited; [ -e src/last ]; true";

#[test]
fn every_path_is_seen_while_and_after_the_log_is_full() {
    let repository = TracedRepository::open(&[], &[]);
    let run = repository.run_script(FULL_LOG_SCRIPT);
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    for name in (1..=8).flat_map(|n| (1..=8).map(move |m| format!("{n}{m}"))) {
        assert!(run.has_absent(&format!("src/{name}-{:0200}", 0)), "{name}");
    }
    assert!(run.has_absent("src/last"), "the last");
}

#[test]
fn a_directory_that_a_program_cannot_enter_is_absent() {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    let program = "#include <unistd.h>
        int main(void) { return chdir(\"src/missing\") == 0; }";
    compile_in(repository.root(), program, "enter", &[]);
    let run = repository.run_script("./enter");
    assert!(run.has_absent("src/missing"));
}

#[test]
fn a_program_that_moves_its_root_holds_the_trace_back() {
    let repository = TracedRepository::open(&[], &[]);
    let program = "#include <unistd.h>
        int main(void) { return chroot(\".\") == 0; }";
    compile_in(repository.root(), program, "move", &[]);
    let run = repository.run_script("./move; true");
    assert_eq!(run.recorded.hazards, [Hazard::Incomplete]);
}

#[test]
fn a_process_left_running_can_still_open_files() {
    let files = [("src/a.txt", "late\n")];
    let repository = TracedRepository::open(&files, &[]);
    repository.make_fifos(&["go", "done"]);
    let script = "(read _ < go; sh -c 'cat src/a.txt' > done) \
                  > /dev/null 2>&1 &";
    let run = repository.run_script(script);
    assert_eq!(run.recorded.hazards, [Hazard::Incomplete]);
    assert_eq!(repository.pass_through_fifos("go", "done"), "late");
}

/// A program that reads and probes through `syscall` alone.
const BY_NUMBER: &str = r#"#define _GNU_SOURCE
#include <fcntl.h>
#include <sys/syscall.h>
#include <unistd.h>
struct how { unsigned long long flags, mode, resolve; };
int main(void) {
  struct how how = {O_RDONLY, 0, 0};
  long file = syscall(SYS_openat2, AT_FDCWD, "src/a.txt", &how, sizeof how);
  syscall(SYS_faccessat2, AT_FDCWD, "src/none.txt", R_OK, 0);
  syscall(SYS_statfs, "src/statfs", 0);
  syscall(SYS_inotify_add_watch, -1, "src/watch", 1);
  syscall(SYS_name_to_handle_at, AT_FDCWD, "src/handle", 0, 0, 0);
  syscall(SYS_open_tree, AT_FDCWD, "src/tree", 0);
  return file < 0;
}
"#;

#[test]
fn a_call_made_by_its_number_is_recorded() {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    compile_in(repository.root(), BY_NUMBER, "numbered", &[]);
    let run = repository.run_script("./numbered");
    assert!(run.has_read("src/a.txt"));
    for missing in ["none.txt", "statfs", "watch", "handle", "tree"] {
        assert!(run.has_absent(&format!("src/{missing}")), "{missing}");
    }
}
