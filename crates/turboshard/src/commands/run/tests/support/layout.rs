//! The files every workspace shares.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::CaseError;

/// The config every workspace carries.
const CONFIG: &str = r"version: 1
turbo:
  tasks: [check]
pools:
  linux:
    runs-on: ubuntu-latest
    has: [linux]
capabilities:
  boom:
    steps:
      - run: echo BOOM; exit 1
  fine:
    steps:
      - run: echo FINE=1 >> $GITHUB_ENV
run:
  cancel-on-failure: [pull_request]
";

/// The turbo.json every workspace shares.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "check": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// The root package.json.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The files at the root of a workspace of `count` packages.
pub(super) struct Layout(pub(super) usize);

impl Layout {
    /// Writes the files every workspace shares.
    pub(super) fn write(&self, root: &Path) -> Result<(), CaseError> {
        let ignored = ".turbo\nout\nnode_modules\n.turboshard\n";
        fs::write(root.join(".gitignore"), ignored)?;
        fs::write(root.join("package.json"), ROOT)?;
        fs::write(
            root.join("pnpm-workspace.yaml"),
            "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
        )?;
        fs::write(root.join("pnpm-lock.yaml"), self.lockfile())?;
        fs::write(root.join("turbo.json"), TURBO_JSON)?;
        fs::create_dir_all(root.join(".github"))?;
        Ok(fs::write(root.join(".github/turboshard.yml"), CONFIG)?)
    }

    /// A pnpm lockfile with no external dependencies.
    fn lockfile(&self) -> String {
        let mut text =
            String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
        for at in 0..self.0 {
            write!(text, "\n  packages/p{at}: {{}}\n").ok();
        }
        text
    }
}
