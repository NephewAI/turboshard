//! Where a batch case installs the commands of its batch and of its tails, in
//! the `node_modules/.bin` directories that a package manager puts on `PATH`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The tail's work: it leaves a file in the member's directory.
pub(crate) const TAIL_BODY: &str = "mkdir -p out && echo tail >> out/tail.txt";

/// The name of the installed batch tool.
const TOOL_NAME: &str = "fake-tool";

/// The name of the installed tail command.
const TAIL_NAME: &str = "member-tail";

/// Where the batch command's tool is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Tool {
    /// A script in the repository root, run through `sh`.
    Script,
    /// Installed only in the root's `node_modules/.bin`.
    RootBin,
    /// Installed nowhere.
    Missing,
}

impl Tool {
    /// Renders the batch's `run` command, followed by `padding` spaces.
    pub(crate) fn render_run(self, padding: usize) -> String {
        let command = match self {
            Self::Script => "exec sh fake-tool.sh {dirs}".to_owned(),
            Self::RootBin | Self::Missing => format!("{TOOL_NAME} {{dirs}}"),
        };
        command + &" ".repeat(padding)
    }
}

/// Where the members' tail command is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Tail {
    /// Written in the batch rules, with no executable of its own.
    Inline,
    /// Installed only in each member's `node_modules/.bin`.
    MemberBin,
    /// Installed only in the root's `node_modules/.bin`.
    RootBin,
    /// Installed nowhere.
    Missing,
}

impl Tail {
    /// Gives the batch's `tail` command.
    pub(crate) fn render_command(self) -> &'static str {
        match self {
            Self::Inline => TAIL_BODY,
            Self::MemberBin | Self::RootBin | Self::Missing => TAIL_NAME,
        }
    }
}

/// Writes the executable `name` with `text` into the `node_modules/.bin` of
/// `dir`.
fn install_executable(dir: &Path, name: &str, text: &str) {
    let bin = dir.join("node_modules/.bin");
    fs::create_dir_all(&bin).unwrap();
    let file = bin.join(name);
    fs::write(&file, format!("#!/bin/sh\n{text}")).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Installs what `tool` and `tail` say into the workspace at `root`, whose
/// first `members` packages run in batches; `tool_text` is the batch tool.
pub(crate) fn install_bins(
    root: &Path,
    members: usize,
    (tool, tail): (Tool, Tail),
    tool_text: &str,
) {
    if matches!(tool, Tool::RootBin) {
        install_executable(root, TOOL_NAME, tool_text);
    }
    match tail {
        Tail::RootBin => install_executable(root, TAIL_NAME, TAIL_BODY),
        Tail::MemberBin => (0..members).for_each(|at| {
            let package = root.join(format!("packages/p{at}"));
            install_executable(&package, TAIL_NAME, TAIL_BODY);
        }),
        Tail::Inline | Tail::Missing => {}
    }
}
