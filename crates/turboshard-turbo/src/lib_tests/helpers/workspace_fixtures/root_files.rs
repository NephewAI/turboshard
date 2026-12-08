//! Writes the files at the root of a fixture workspace.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::lib_tests::helpers::test_failure::TestFailure;

/// The root `package.json` text that every workspace shares.
const ROOT_PACKAGE: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The `turbo.json` text that most workspaces share.
pub(crate) const TURBO_JSON: &str = r#"{
  "tasks": {
    "build": {
      "dependsOn": ["^build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    },
    "test": {
      "dependsOn": ["build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    }
  }
}
"#;

/// Writes every root file, for the packages named `names` and with `turbo_json`
/// as the `turbo.json`.
pub(crate) fn write_root_files(
    root: &Path,
    names: &[String],
    turbo_json: &str,
) -> Result<(), TestFailure> {
    fs::write(root.join(".gitignore"), ".turbo\nout\nnode_modules\n")?;
    fs::write(root.join("package.json"), ROOT_PACKAGE)?;
    fs::write(
        root.join("pnpm-workspace.yaml"),
        "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
    )?;
    fs::write(root.join("pnpm-lock.yaml"), render_pnpm_lockfile(names))?;
    fs::write(root.join("turbo.json"), turbo_json)?;
    Ok(())
}

/// Renders a pnpm lockfile with no external dependencies.
fn render_pnpm_lockfile(names: &[String]) -> String {
    let mut text =
        String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
    names.iter().enumerate().for_each(|(n, _)| {
        write!(text, "\n  packages/p{n}: {{}}\n").ok();
    });
    text
}
