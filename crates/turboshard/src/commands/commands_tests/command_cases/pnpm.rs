//! Test code that writes the files every generated pnpm workspace shares.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::CaseError;

/// The root `package.json` content, which pins the linked turbo.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The root files of a workspace with `packages` packages named
/// `packages/p<n>`.
pub(crate) struct PnpmRoot<'a> {
    /// The content of `turbo.json`.
    pub(crate) turbo_json: &'a str,
    /// The content of `turboshard.yml`.
    pub(crate) config: &'a str,
    /// The number of packages that the workspace has.
    pub(crate) packages: usize,
}

impl PnpmRoot<'_> {
    /// Writes the files that every workspace shares under `root`.
    pub(crate) fn write_shared_files(
        &self,
        root: &Path,
    ) -> Result<(), CaseError> {
        fs::create_dir_all(root.join(".github"))?;
        let workspace =
            "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n";
        let files = [
            (".gitignore", ".turbo\n.turboshard\nout\nnode_modules\n"),
            ("package.json", ROOT),
            ("pnpm-workspace.yaml", workspace),
            ("turbo.json", self.turbo_json),
            (".github/turboshard.yml", self.config),
        ];
        files
            .into_iter()
            .try_for_each(|(name, text)| fs::write(root.join(name), text))?;
        Ok(fs::write(
            root.join("pnpm-lock.yaml"),
            self.lockfile_text(),
        )?)
    }

    /// Gives a pnpm lockfile with no external dependencies.
    fn lockfile_text(&self) -> String {
        let head = "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n";
        (0..self.packages).fold(head.to_owned(), |mut text, at| {
            write!(text, "\n  packages/p{at}: {{}}\n").ok();
            text
        })
    }
}
