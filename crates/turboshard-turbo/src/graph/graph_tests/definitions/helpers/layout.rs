//! Writes a one-package workspace to disk for one task definition.

use std::fs;
use std::path::Path;

use super::super::TaskDefinitionCase;
use super::kinds::{CachingChoice, DefinedChoice};
use crate::lib_tests::helpers::workspace_runs::{
    TestFailure, commit_all, run_git, write_root_files,
};

/// A one-package workspace on disk for one task definition, rooted at the path
/// it holds.
pub(crate) struct DefinitionLayout<'a>(pub(crate) &'a Path);

impl DefinitionLayout<'_> {
    /// Returns the `turbo.json` text, in which `build` depends on the
    /// package-scoped `gen`.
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

    /// Returns the `package.json` text of the package named `package`.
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

    /// Writes the workspace for `package` and commits it to git.
    pub(crate) fn write_definition_files(
        &self,
        definition: TaskDefinitionCase,
        package: &str,
    ) -> Result<(), TestFailure> {
        let turbo_json = Self::turbo_json(definition, package);
        write_root_files(self.0, &[package.to_owned()], &turbo_json)?;
        let manifest = self.0.join("packages/p0/package.json");
        fs::create_dir_all(manifest.parent().unwrap_or(self.0))?;
        fs::write(manifest, Self::package_json(definition, package))?;
        run_git(self.0, &["init", "-q", "-b", "main"])?;
        commit_all(self.0)
    }
}
