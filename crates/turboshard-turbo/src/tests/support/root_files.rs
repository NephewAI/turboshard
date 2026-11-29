use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::failure::TestFailure;

/// The package.json every workspace root shares.
const ROOT_PACKAGE: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The turbo.json every workspace shares.
const TURBO_JSON: &str = r#"{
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

/// The files at a workspace's root.
pub(super) struct RootFiles;

impl RootFiles {
    /// Writes every root file, for packages named `names`.
    pub(super) fn write_root_files(
        root: &Path,
        names: &[String],
    ) -> Result<(), TestFailure> {
        fs::write(root.join(".gitignore"), ".turbo\nout\nnode_modules\n")?;
        fs::write(root.join("package.json"), ROOT_PACKAGE)?;
        fs::write(
            root.join("pnpm-workspace.yaml"),
            "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
        )?;
        fs::write(
            root.join("pnpm-lock.yaml"),
            Self::render_pnpm_lockfile(names),
        )?;
        fs::write(root.join("turbo.json"), TURBO_JSON)?;
        Ok(())
    }

    /// A pnpm lockfile with no external dependencies.
    fn render_pnpm_lockfile(names: &[String]) -> String {
        let mut text =
            String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
        names.iter().enumerate().for_each(|(n, _)| {
            write!(text, "\n  packages/p{n}: {{}}\n").ok();
        });
        text
    }
}
