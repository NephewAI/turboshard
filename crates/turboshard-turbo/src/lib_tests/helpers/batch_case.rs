//! A workspace whose `build` tasks run as batches of a fake tool that writes a
//! Checkstyle report, and the shard run over it.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use turboshard_plan::{BatchRules, CapFlag, CapName, TaskConcurrency, TaskKey};

use super::bin_installs::{Tail, Tool, install_bins};
use super::{
    GitClone, NoSetups, PASSING, WrittenWorkspace, build_timed_entry,
    commit_all, run_quietly,
};
use crate::TurboError;
use crate::scheduler::{CapabilityReadiness, TaskFailureListener};
use crate::shard::{ShardOptions, ShardOutcome};

/// The script of every member, which leaves a file that shows it ran alone.
const MEMBER_SCRIPT: &str = "mkdir -p out && echo solo > out/solo.txt";

/// The fake tool: it logs its arguments, then acts by the text of `mode.txt`.
/// A member whose directory holds a `FAIL` file gets an error entry.
const FAKE_TOOL: &str = r#"echo "$# $*" >> tool.log
case $(cat mode.txt) in
crash) exit 2;;
signal) kill -9 $$;;
hang) echo $$ > tool.pid; exec sleep 60;;
garbage) echo 'not a report'; exit 0;;
stray) echo '<checkstyle><file name="elsewhere/x.ts">
<error severity="error" message="m"/></file></checkstyle>'; exit 1;;
liar) echo '<checkstyle></checkstyle>'; exit 1;;
esac
echo '<?xml version="1.0"?><checkstyle version="4.3">'
status=0
for dir in "$@"; do
  echo "<file name=\"$dir/src/index.txt\">"
  if [ -e "$dir/FAIL" ]; then
    echo '<error line="3" column="4" severity="error"
      message="bad &apos;it&apos;" source="fake(rule)"/>'
    echo '<error line="5" column="1" severity="warning"
      message="meh" source="fake(soft)"/>'
    status=1
  fi
  if [ -e "$dir/WARN" ]; then
    echo '<error line="7" column="2" severity="warning"
      message="careful" source="fake(soft)"/>'
    [ "$(cat mode.txt)" = deny ] && status=1
  fi
  echo '</file>'
done
echo '</checkstyle>'
exit $status
"#;

/// What a case writes before it runs.
#[derive(Clone, Copy)]
pub(crate) struct CaseSpec {
    /// How many packages run their `build` in batches.
    pub(crate) members: usize,
    /// The `build` scripts of packages that are not members.
    pub(crate) others: &'static [&'static str],
    /// The members whose directory holds a `FAIL` file.
    pub(crate) failing: &'static [usize],
    /// The members whose directory holds a `WARN` file, which gets a warning
    /// entry and, in `deny` mode, a failing exit.
    pub(crate) warning: &'static [usize],
    /// The batch's `fail-on` level, `error` or `warning`.
    pub(crate) fail_on: &'static str,
    /// What `mode.txt` says: `pass`, `deny` or a way for the tool to go wrong.
    pub(crate) mode: &'static str,
    /// The most members in one batch.
    pub(crate) max_members: u16,
    /// The packages that a member depends on, as pairs of the member's index
    /// and the index of the package it waits on, members first.
    pub(crate) needs: &'static [(usize, usize)],
    /// The packages tagged `needs:setup`, which wait for a setup.
    pub(crate) gated: &'static [usize],
    /// Where the batch command's tool is installed.
    pub(crate) tool: Tool,
    /// Where the members' tail command is installed.
    pub(crate) tail: Tail,
    /// Spaces to add after the batch command, to make it too long to start.
    pub(crate) padding: usize,
}

impl CaseSpec {
    /// Renders the `package.json` of package `at`, whose `build` is `script`
    /// and which depends on the packages that `needs` names for it.
    fn render_manifest(
        &self,
        written: &WrittenWorkspace,
        at: usize,
        script: &str,
    ) -> String {
        let waits_on = self.needs.iter().filter(|(member, _)| *member == at);
        let dependencies: serde_json::Map<String, serde_json::Value> = waits_on
            .map(|(_, dep)| (written.name_package(*dep), "workspace:*".into()))
            .collect();
        serde_json::json!({
            "name": written.name_package(at),
            "version": "1.0.0",
            "scripts": { "build": script },
            "dependencies": dependencies,
        })
        .to_string()
    }

    /// Writes the packages' scripts, the `FAIL` files, the tool and its mode
    /// into `written`.
    fn write_files(&self, written: &WrittenWorkspace) {
        let root = written.root_dir();
        let scripts = std::iter::repeat_n(MEMBER_SCRIPT, self.members)
            .chain(self.others.iter().copied());
        for (at, script) in scripts.enumerate() {
            let manifest = self.render_manifest(written, at, script);
            let package = root.join(format!("packages/p{at}"));
            fs::write(package.join("package.json"), manifest).unwrap();
        }
        let gate = r#"{"extends":["//"],"tags":["needs:setup"]}"#;
        let marks = [
            ("FAIL", "", self.failing),
            ("WARN", "", self.warning),
            ("turbo.json", gate, self.gated),
        ];
        for (name, text, members) in marks {
            for at in members {
                let marker = root.join(format!("packages/p{at}/{name}"));
                fs::write(marker, text).unwrap();
            }
        }
        fs::write(root.join("fake-tool.sh"), FAKE_TOOL).unwrap();
        fs::write(root.join("mode.txt"), self.mode).unwrap();
    }
}

/// The workspace and the clone that a shard runs in.
pub(crate) struct BatchCase {
    /// The workspace that was written and committed.
    pub(crate) written: WrittenWorkspace,
    /// The clone that the shard runs in.
    pub(crate) clone: GitClone,
    /// The scratch directory of the batches.
    scratch: tempfile::TempDir,
    /// What the case was opened with.
    spec: CaseSpec,
    /// The batch rules of the case.
    rules: BatchRules,
}

impl BatchCase {
    /// Writes the workspace of `spec`, commits it and clones it.
    pub(crate) fn open(spec: CaseSpec) -> Self {
        let count = spec.members.saturating_add(spec.others.len());
        let written = WrittenWorkspace::write_packages(&vec![PASSING; count]);
        let root = written.root_dir();
        spec.write_files(&written);
        commit_all(&root);
        let rules = serde_json::json!({ "build": {
            "script": MEMBER_SCRIPT,
            "run": spec.tool.render_run(spec.padding),
            "format": "checkstyle",
            "fail-on": spec.fail_on,
            "tail": spec.tail.render_command(),
            "max-members": spec.max_members,
        }});
        Self {
            clone: GitClone::clone_repository(&root),
            written,
            spec,
            scratch: tempfile::tempdir().unwrap(),
            rules: serde_json::from_value(rules).unwrap(),
        }
    }

    /// Runs the next shard in a fresh clone, which has the cache but none of
    /// the files that earlier runs left.
    pub(crate) fn switch_to_fresh_clone(&mut self) {
        self.clone = GitClone::clone_repository(&self.written.root_dir());
    }

    /// Returns the task of package `at`.
    pub(crate) fn key_build(&self, at: usize) -> TaskKey {
        self.written.key_task(at, "build")
    }

    /// Returns the options of a run that batches, with `listener` hearing the
    /// first failure.
    pub(crate) fn batch_options(
        &self,
        listener: Option<Arc<dyn TaskFailureListener>>,
    ) -> ShardOptions {
        ShardOptions {
            batch_rules: self.rules.clone(),
            scratch_dir: self.scratch.path().to_path_buf(),
            failure_listener: listener,
            ..self.written.shard_options()
        }
    }

    /// Runs the `build` of the packages `at` in one shard with `slots` tasks at
    /// a time; earlier packages start first.
    pub(crate) async fn run_builds(
        &self,
        at: &[usize],
        slots: TaskConcurrency,
        options: ShardOptions,
    ) -> Result<ShardOutcome, TurboError> {
        self.run_builds_on(at, slots, options, Arc::new(NoSetups))
            .await
    }

    /// Runs the builds as `run_builds` does, with `readiness` as the setup
    /// that the packages tagged `needs:setup` wait for.
    pub(crate) async fn run_builds_on(
        &self,
        at: &[usize],
        slots: TaskConcurrency,
        options: ShardOptions,
        readiness: Arc<dyn CapabilityReadiness>,
    ) -> Result<ShardOutcome, TurboError> {
        let ranked = at.iter().rev().zip(1u32..);
        let ranked: Vec<(TaskKey, u32)> = ranked
            .map(|(at, rank)| (self.key_build(*at), rank))
            .collect();
        let mut entry = build_timed_entry(&ranked);
        entry.concurrency = slots;
        entry.needs.insert(CapName::from("setup"), CapFlag::On);
        let spec = &self.spec;
        let installs = (spec.tool, spec.tail);
        install_bins(
            &self.clone.root_path(),
            spec.members,
            installs,
            FAKE_TOOL,
        );
        let root = self.clone.turbo_root();
        run_quietly(root, &entry, readiness, options).await
    }

    /// Reads a file of package `at`, if it exists.
    pub(crate) fn read_package_file(
        &self,
        at: usize,
        file: &str,
    ) -> Option<String> {
        let path = self
            .clone
            .root_path()
            .join(format!("packages/p{at}/{file}"));
        fs::read_to_string(path).ok()
    }

    /// Reads the directories that the tool was given in each run, sorted.
    pub(crate) fn read_tool_runs(&self) -> Vec<Vec<String>> {
        let log = self.clone.root_path().join("tool.log");
        let text = fs::read_to_string(log).unwrap_or_default();
        let runs = text.lines().map(|line| {
            let mut dirs: Vec<String> =
                line.split(' ').skip(1).map(str::to_owned).collect();
            dirs.sort();
            dirs
        });
        runs.collect()
    }

    /// Gives the path of the file that a hanging tool writes its pid to.
    pub(crate) fn locate_tool_pid(&self) -> PathBuf {
        self.clone.root_path().join("tool.pid")
    }
}
