//! The files every workspace shares.

use std::path::Path;

use super::CaseError;
use crate::commands::tests::support::pnpm::PnpmRoot;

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

/// The files at the root of a workspace of `count` packages.
pub(super) struct WorkspaceLayout(pub(super) usize);

impl WorkspaceLayout {
    /// Writes the files every workspace shares.
    pub(super) fn write_shared_files(
        &self,
        root: &Path,
    ) -> Result<(), CaseError> {
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config: CONFIG,
            packages: self.0,
        };
        shared.write_shared_files(root)
    }
}
