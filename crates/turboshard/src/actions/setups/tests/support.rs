//! A scratch repository to run setups in, with real `bash` and `node`.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use crate::actions::api::Zipball;

use crate::actions::setups::{
    ActionRefError, ActionUse, BaseEnv, ContextName, Contexts, Matrix, Problem,
    Setup, SetupBody, SetupPlan, Setups, ShardStatus, Sink,
};
use crate::environment::{
    Host, InputName, InputValue, RunContext, RunnerArch, RunnerContext,
    RunnerDebug, RunnerOs, VarName, VarValue,
};
use crate::readiness::{EnvValue, Exports};

mod scenarios;

pub(super) use scenarios::{
    Contract, Failures, FileCommands, Ordered, PostChain, Unpacked,
};

/// Runs an async case inside a bolero property on a multi-thread test.
pub(super) struct Block;

/// A temporary repository with a runner's temp and tool cache beside it.
pub(super) struct Repo {
    /// Holds everything, removed on drop.
    dir: tempfile::TempDir,
    /// What setups print.
    log: Capture,
}

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(super) fn on<Case: Future>(case: Case) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}

impl Repo {
    /// Capability names as a set.
    pub(super) fn caps(names: &[&str]) -> BTreeSet<CapName> {
        names.iter().map(|n| CapName::from(*n)).collect()
    }

    /// The value an export set has for a variable.
    pub(super) fn env_of(exports: &Exports, name: &str) -> Option<String> {
        let found = exports.env.iter().find(|(k, _)| k.0 == name);
        found.map(|(_, v)| v.to_string())
    }
}

impl Repo {
    /// An empty repository.
    pub(super) fn new() -> io::Result<Self> {
        let repo = Self {
            dir: tempfile::tempdir()?,
            log: Capture::default(),
        };
        for sub in ["work", "temp", "tools"] {
            std::fs::create_dir_all(repo.dir.path().join(sub))?;
        }
        Ok(repo)
    }

    /// The checkout.
    pub(super) fn work(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    /// Writes a file in the checkout, making directories.
    pub(super) fn write(&self, relative: &str, text: &str) -> io::Result<()> {
        let path = self.work().join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)
    }

    /// Copies a directory of this repository's own `.github/actions` into the checkout.
    pub(super) fn copy_actions(&self, name: &str) -> io::Result<()> {
        let from = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/actions")
            .join(name);
        let to = self.work().join(".github/actions").join(name);
        Self::copy(&from, &to)
    }

    /// Copies a directory tree.
    fn copy(from: &Path, to: &Path) -> io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                Self::copy(&entry.path(), &target)?;
            } else {
                std::fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }

    /// The run, with the checkout as its workspace.
    fn run_context(&self) -> RunContext {
        RunContext {
            host: Host::Github,
            repository: None,
            api_url: None,
            server_url: None,
            run_id: None,
            run_attempt: None,
            workflow_ref: None,
            event_name: None,
            event_path: None,
            sha: None,
            git_ref: None,
            ref_name: None,
            head_ref: None,
            workspace: Some(self.work()),
        }
    }

    /// The contexts: a Linux runner whose env is this build's `PATH`.
    pub(super) fn contexts(&self) -> io::Result<Contexts> {
        let runner = RunnerContext {
            os: Some(RunnerOs::Linux),
            arch: Some(RunnerArch::X64),
            temp: Some(self.dir.path().join("temp")),
            tool_cache: Some(self.dir.path().join("tools")),
            name: None,
            debug: RunnerDebug::Off,
        };
        let path = option_env!("PATH").unwrap_or("/usr/bin:/bin");
        let env: BaseEnv = [(VarName::from("PATH"), VarValue::from(path))]
            .into_iter()
            .collect();
        let matrix = Matrix::of(&serde_json::json!({"name": "test 1/1"}))
            .map_err(io::Error::other)?;
        Ok(Contexts::new(self.run_context(), runner, env, &matrix)
            .map_err(io::Error::other)?
            .with_sink(Sink::to(self.log.clone())))
    }

    /// Everything the setups printed.
    pub(super) fn printed(&self) -> String {
        self.log.contents()
    }

    /// Checks the setups and starts those `needs` names.
    pub(super) fn start(
        &self,
        setups: Vec<Setup>,
        needs: &[&str],
    ) -> io::Result<Setups> {
        let plan =
            SetupPlan::check(setups, &self.work()).map_err(io::Error::other)?;
        let needs: BTreeSet<CapName> =
            needs.iter().map(|n| CapName::from(*n)).collect();
        Ok(Setups::start(&plan, &needs, self.contexts()?))
    }

    /// Reads a file of the checkout.
    pub(super) fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.work().join(relative)).unwrap_or_default()
    }
}

impl Setup {
    /// A setup running a local action with inputs.
    pub(super) fn action(
        name: &str,
        path: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        let used = ActionUse {
            uses: format!("$/{path}").parse().map_err(io::Error::other)?,
            with: with
                .iter()
                .map(|(k, v)| (InputName::from(*k), InputValue::from(*v)))
                .collect(),
            env: BTreeMap::<EnvVar, EnvValue>::new(),
        };
        Ok(Self {
            capability: CapName::from(name),
            body: SetupBody::Action(used),
            after: BTreeSet::new(),
        })
    }

    /// A setup of workflow steps written as YAML.
    pub(super) fn steps(name: &str, yaml: &str) -> Self {
        let steps: Vec<Step> =
            serde_yaml_ng::from_str(yaml).unwrap_or_default();
        Self {
            capability: CapName::from(name),
            body: SetupBody::Steps(steps),
            after: BTreeSet::new(),
        }
    }

    /// The same setup, started after others.
    pub(super) fn after(mut self, others: &[&str]) -> Self {
        self.after = others.iter().map(|o| CapName::from(*o)).collect();
        self
    }
}

/// A post action's `post-if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PostIf {
    /// `success()`.
    Success,
    /// `failure()`.
    Failure,
    /// `always()`.
    Always,
    /// `cancelled()`.
    Cancelled,
    /// None written, so `always()`.
    Default,
}

impl PostIf {
    /// Every kind.
    pub(super) const ALL: [Self; 5] = [
        Self::Success,
        Self::Failure,
        Self::Always,
        Self::Cancelled,
        Self::Default,
    ];

    /// A directory-safe name.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Always => "always",
            Self::Cancelled => "cancelled",
            Self::Default => "default",
        }
    }

    /// The `post-if` line, if any.
    fn line(self) -> &'static str {
        match self {
            Self::Success => "  post-if: success()\n",
            Self::Failure => "  post-if: failure()\n",
            Self::Always => "  post-if: always()\n",
            Self::Cancelled => "  post-if: cancelled()\n",
            Self::Default => "",
        }
    }

    /// Whether the post step runs when the shard ends with `status`.
    pub(super) fn holds(self, status: ShardStatus) -> bool {
        match self {
            Self::Success => status == ShardStatus::Success,
            Self::Failure => status == ShardStatus::Failure,
            Self::Cancelled => status == ShardStatus::Cancelled,
            Self::Always | Self::Default => true,
        }
    }
}

impl Repo {
    /// Writes a JavaScript action whose post prints `POST <tag>`.
    pub(super) fn write_post_action(&self, kind: PostIf) -> io::Result<()> {
        let dir = format!(".github/actions/post-{}", kind.name());
        let yaml = format!(
            "name: post\ninputs:\n  tag: {{}}\nruns:\n  using: node24\n  main: index.js\n  post: index.js\n{}",
            kind.line()
        );
        self.write(&format!("{dir}/action.yml"), &yaml)?;
        let js = "if (process.env.STATE_r) { console.log('POST ' + process.env.INPUT_TAG); } else { require('node:fs').appendFileSync(process.env.GITHUB_STATE, 'r=1\\n'); }\n";
        self.write(&format!("{dir}/index.js"), js)
    }

    /// Text indented four spaces, for a YAML block.
    pub(super) fn indent(text: &str) -> String {
        let lines = text.lines();
        lines.fold(String::new(), |mut out, line| {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
            out
        })
    }
}

/// Numbered files' contents.
pub(super) type Numbered = (u8, Vec<u8>);

/// A file name and its bytes.
type Named = (String, Vec<u8>);

/// Zip archives as GitHub serves them.
pub(super) struct Zips;

impl Zips {
    /// The archive: one top directory holding `f<n>` for each distinct `n`, the last write winning.
    pub(super) fn of(files: &[Numbered]) -> io::Result<Zipball> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer
            .start_file("o-r-abc/", options)
            .map_err(io::Error::other)
            .ok();
        for (name, bytes) in Self::expected(files) {
            writer
                .start_file(format!("o-r-abc/{name}"), options)
                .map_err(io::Error::other)?;
            writer.write_all(&bytes)?;
        }
        let done = writer.finish().map_err(io::Error::other)?;
        Ok(Zipball(bytes::Bytes::from(done.into_inner())))
    }

    /// What unpacking should leave: name and bytes.
    pub(super) fn expected(files: &[Numbered]) -> Vec<Named> {
        let last: BTreeMap<u8, Vec<u8>> = files.iter().cloned().collect();
        last.into_iter()
            .map(|(n, bytes)| (format!("f{n}"), bytes))
            .collect()
    }
}

/// One way a setup can be wrong, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Defect {
    /// Nothing is wrong.
    Valid,
    /// `${{ 1 + }}`.
    BadSyntax,
    /// `${{ github.sha`.
    Unclosed,
    /// Reads `secrets`.
    Secrets,
    /// Reads `vars`.
    Vars,
    /// Reads `needs`.
    Needs,
    /// Reads `inputs` outside an action.
    Inputs,
    /// A step id another setup has.
    DuplicateId,
    /// A local action with no `action.yml`.
    MissingAction,
    /// A Docker action.
    DockerAction,
    /// An action that runs python.
    BadRuntime,
    /// A remote action pinned to a tag.
    UnpinnedRemote,
    /// A `docker://` step.
    DockerImage,
    /// An `after` with no setup.
    UnknownAfter,
    /// Two setups after each other.
    Cycle,
    /// Reads the output of a step nobody has.
    UnknownRead,
}

impl Defect {
    /// Every defect.
    pub(super) const ALL: [Self; 16] = [
        Self::Valid,
        Self::BadSyntax,
        Self::Unclosed,
        Self::Secrets,
        Self::Vars,
        Self::Needs,
        Self::Inputs,
        Self::DuplicateId,
        Self::MissingAction,
        Self::DockerAction,
        Self::BadRuntime,
        Self::UnpinnedRemote,
        Self::DockerImage,
        Self::UnknownAfter,
        Self::Cycle,
        Self::UnknownRead,
    ];

    /// The step YAML of the setup `bad`.
    fn step(self) -> String {
        let run = |text: &str| format!("- shell: bash\n  run: {text}\n");
        let uses = |text: &str| format!("- uses: {text}\n");
        match self {
            Self::Valid => format!(
                "- id: s1\n  shell: bash\n  if: success() && matrix.name != 'x'\n  run: echo ${{{{ github.sha }}}} ${{{{ env.X }}}} ${{{{ steps.good1.outputs.x }}}}\n{}{}",
                uses("$/.github/actions/good"),
                uses(&format!("actions/cache@{}", "a".repeat(40))),
            ),
            Self::BadSyntax => run("echo ${{ 1 + }}"),
            Self::Unclosed => run("echo ${{ github.sha"),
            Self::Secrets => run("echo ${{ secrets.TOKEN }}"),
            Self::Vars => run("echo ${{ vars.X }}"),
            Self::Needs => run("echo ${{ needs.a.outputs.b }}"),
            Self::Inputs => run("echo ${{ inputs.x }}"),
            Self::DuplicateId => {
                "- id: good1\n  shell: bash\n  run: true\n".to_owned()
            }
            Self::MissingAction => uses("$/.github/actions/nope"),
            Self::DockerAction => uses("$/.github/actions/dockerized"),
            Self::BadRuntime => uses("$/.github/actions/python"),
            Self::UnpinnedRemote => uses("actions/cache@v4"),
            Self::DockerImage => uses("docker://alpine:3"),
            Self::UnknownAfter | Self::Cycle => run("true"),
            Self::UnknownRead => run("echo ${{ steps.ghost.outputs.x }}"),
        }
    }

    /// The repository's local actions and the setups `good` and `bad`.
    pub(super) fn setups(self, repo: &Repo) -> io::Result<Vec<Setup>> {
        repo.write(
            ".github/actions/good/action.yml",
            "name: good\ninputs:\n  x:\n    default: ${{ github.sha }}\nruns:\n  using: composite\n  steps:\n    - shell: bash\n      run: echo ${{ inputs.x }}\n",
        )?;
        repo.write(
            ".github/actions/dockerized/action.yml",
            "name: d\nruns:\n  using: docker\n  image: Dockerfile\n",
        )?;
        repo.write(
            ".github/actions/python/action.yml",
            "name: p\nruns:\n  using: python\n  main: x.py\n",
        )?;
        let good =
            Setup::steps("good", "- id: good1\n  shell: bash\n  run: true\n");
        let bad = Setup::steps("bad", &self.step());
        Ok(match self {
            Self::UnknownAfter => vec![good, bad.after(&["ghost"])],
            Self::Cycle => vec![good.after(&["bad"]), bad.after(&["good"])],
            _ => vec![good, bad],
        })
    }

    /// Whether a problem is the one this defect should cause.
    pub(super) fn explains(self, problem: &Problem) -> bool {
        match (self, problem) {
            (Self::BadSyntax | Self::Unclosed, Problem::Expression(_))
            | (Self::Inputs, Problem::InputsOutsideAction)
            | (Self::DuplicateId, Problem::DuplicateId { .. })
            | (Self::MissingAction, Problem::Action(_))
            | (Self::DockerAction, Problem::Docker { .. })
            | (Self::BadRuntime, Problem::Runtime { .. })
            | (
                Self::UnpinnedRemote,
                Problem::Reference(ActionRefError::NotPinned { .. }),
            )
            | (
                Self::DockerImage,
                Problem::Reference(ActionRefError::Docker { .. }),
            )
            | (Self::UnknownAfter, Problem::UnknownAfter { .. })
            | (Self::Cycle, Problem::Cycle { .. })
            | (Self::UnknownRead, Problem::UnknownStep { .. }) => true,
            (Self::Secrets, Problem::Unavailable { context }) => {
                *context == ContextName::Secrets
            }
            (Self::Vars, Problem::Unavailable { context }) => {
                *context == ContextName::Vars
            }
            (Self::Needs, Problem::Unavailable { context }) => {
                *context == ContextName::Needs
            }
            _ => false,
        }
    }
}

/// A writer whose clones share one buffer, for what setups print.
#[derive(Debug, Clone, Default)]
pub(super) struct Capture(Arc<Mutex<Vec<u8>>>);

impl Capture {
    /// Everything written so far, as text.
    fn contents(&self) -> String {
        let buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

impl Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
