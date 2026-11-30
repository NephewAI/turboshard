//! A one-package workspace on disk for one definition.

use std::fs;
use std::path::Path;

use super::TaskDefinitionCase;
use super::kinds::{CachingChoice, DefinedChoice};
use crate::tests::support::{GitFixture, TestFailure};

/// The lockfile every case shares.
const LOCK: &str = "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n\n  \
                    packages/p: {}\n";

/// The root package.json every case shares.
const ROOT: &str =
    r#"{"name":"root","private":true,"packageManager":"pnpm@9.0.0"}"#;

/// A one-package workspace on disk for one definition.
pub(super) struct DefinitionLayout<'a>(pub(super) &'a Path);

impl DefinitionLayout<'_> {
    /// The turbo.json: `build` depends on the scoped `gen`.
    fn turbo_json(definition: TaskDefinitionCase, package: &str) -> String {
        let flags = r#""futureFlags":{"experimentalTaskCommand":true}"#;
        let cache = definition.caching == CachingChoice::On;
        let command = definition.command.json_text();
        let tags = definition.tags.json_text();
        let pass = definition.pass.json_text();
        let build = format!(r#""build":{{"dependsOn":["{package}#gen"]}}"#);
        let generated = format!(
            r#""{package}#gen":{{"cache":{cache}{command}{tags}{pass}}}"#
        );
        format!(r#"{{{flags},"tasks":{{{build},{generated}}}}}"#)
    }

    /// The package.json of the package named `package`.
    fn package_json(definition: TaskDefinitionCase, package: &str) -> String {
        let gen_script = if definition.defined == DefinedChoice::Yes {
            r#","gen":"echo gen""#
        } else {
            ""
        };
        let scripts = format!(r#"{{"build":"echo build"{gen_script}}}"#);
        format!(
            r#"{{"name":"{package}","version":"1.0.0","scripts":{scripts}}}"#
        )
    }

    /// Writes the workspace for `package` and commits it.
    pub(super) fn write_definition_files(
        &self,
        definition: TaskDefinitionCase,
        package: &str,
    ) -> Result<(), TestFailure> {
        let files = [
            (".gitignore", ".turbo\nnode_modules\n".to_owned()),
            (
                "pnpm-workspace.yaml",
                "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n"
                    .to_owned(),
            ),
            ("package.json", ROOT.to_owned()),
            ("pnpm-lock.yaml", LOCK.to_owned()),
            ("turbo.json", Self::turbo_json(definition, package)),
            (
                "packages/p/package.json",
                Self::package_json(definition, package),
            ),
        ];
        files.into_iter().try_for_each(|(name, text)| {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap_or(self.0))?;
            fs::write(path, text)
        })?;
        GitFixture::run_git(self.0, &["init", "-q", "-b", "main"])?;
        GitFixture::commit_all(self.0)
    }
}
