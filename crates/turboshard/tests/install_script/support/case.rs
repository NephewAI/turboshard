//! One case's directories, script and checksums.

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::cache::Cache;
use super::server::{Server, Tamper};

/// The script as it is committed, with the runner's expression still in it.
pub const SCRIPT: &str = include_str!("../../../../../action/install.sh");

/// The launcher the action runs, which starts the installed binary.
pub const LAUNCHER: &str = include_str!("../../../../../action/index.js");

/// One case's directories, script and checksums.
pub struct Case {
    /// The directory everything lives in.
    pub root: tempfile::TempDir,
    /// This case's prefix on the shared server.
    pub id: usize,
    /// The shared server.
    pub server: Arc<Server>,
}

impl Case {
    /// Lays out the action directory, the checksums and the server's builds.
    pub fn new(code: u8, tamper: Tamper) -> Option<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let server = Server::shared()?;
        let root = tempfile::tempdir().ok()?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::fs::create_dir_all(root.path().join("action")).ok()?;
        std::fs::create_dir_all(root.path().join("workspace")).ok()?;
        std::fs::write(root.path().join("action/install.sh"), SCRIPT).ok()?;
        std::fs::write(root.path().join("action/index.js"), LAUNCHER).ok()?;
        let checksums = server.publish(id, code, tamper)?;
        std::fs::write(root.path().join("action/checksums.json"), checksums)
            .ok()?;
        Some(Self { root, id, server })
    }

    /// Writes the repository's package.json with a turbo dependency, if any.
    pub fn pin(&self, turbo: Option<&str>) -> std::io::Result<()> {
        let dep = turbo
            .map(|v| format!(", \"devDependencies\": {{ \"turbo\": \"{v}\" }}"))
            .unwrap_or_default();
        self.manifest(&format!("{{ \"name\": \"x\"{dep} }}\n"))
    }

    /// Writes the repository's package.json as given.
    pub fn manifest(&self, text: &str) -> std::io::Result<()> {
        std::fs::write(self.path("workspace/package.json"), text)
    }

    /// A path inside the case's directory.
    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    /// The tool cache the script installs into.
    pub const fn cache(&self) -> Cache<'_> {
        Cache(self)
    }

    /// Runs the launcher as a runner would, with `extra` variables on top.
    pub fn run(&self, os: &str, arch: &str, extra: &[(&str, &str)]) -> Output {
        let action = self.path("action");
        let releases =
            format!("http://127.0.0.1:{}/{}", self.server.port, self.id);
        let mut command = Command::new("node");
        command
            .arg(action.join("index.js"))
            .env_remove("TURBOSHARD_BIN");
        command
            .env("RUNNER_OS", os)
            .env("RUNNER_ARCH", arch)
            .env("GITHUB_ACTION_PATH", &action);
        command
            .env("RUNNER_TOOL_CACHE", self.path("tool-cache"))
            .env("GITHUB_WORKSPACE", self.path("workspace"));
        command
            .env("TURBOSHARD_RELEASES", releases)
            .env("FAKE_OUT", self.path("seen"));
        command.envs(extra.iter().copied());
        command.output().unwrap_or_else(|e| Output {
            status: std::process::ExitStatus::default(),
            stdout: e.to_string().into_bytes(),
            stderr: vec![],
        })
    }

    /// What the fake binary recorded, if it ran.
    pub fn seen(&self) -> Option<String> {
        std::fs::read_to_string(self.path("seen")).ok()
    }
}
