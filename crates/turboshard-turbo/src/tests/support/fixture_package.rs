use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::script_kind::ScriptKind;
use super::tag_kind::TagKind;
use super::test_failure::TestFailure;

/// One package of a workspace.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FixturePackage {
    /// Bit `n` depends on package `n`, when that comes earlier.
    #[generator(0..8u8)]
    pub(super) links: u8,
    /// The `build` script.
    pub(super) build: ScriptKind,
    /// The `test` script.
    pub(super) test: ScriptKind,
    /// The tags its turbo.json gives.
    pub(super) tags: TagKind,
}

impl FixturePackage {
    /// The earlier packages this one depends on.
    pub(super) fn find_dependency_indices(&self, at: usize) -> Vec<usize> {
        [1u8, 2, 4]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| self.links & **bit != 0)
            .map(|(n, _)| n)
            .collect()
    }

    /// The `"name": "command"` entries of the scripts it has.
    fn collect_script_entries(&self) -> Vec<String> {
        let scripts = [("build", self.build), ("test", self.test)];
        let text = |(name, script): (&str, ScriptKind)| {
            script
                .script_text(name)
                .map(|text| format!("\"{name}\": \"{text}\""))
        };
        scripts.into_iter().filter_map(text).collect()
    }

    /// Writes the package's manifest and one source file.
    pub(super) fn write_package_dir(
        &self,
        root: &Path,
        at: usize,
        names: &[String],
    ) -> Result<(), TestFailure> {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(
            directory.join("src").join("index.txt"),
            format!("package {at}\n"),
        )?;
        fs::write(directory.join("NOTES.md"), "notes\n")?;
        let deps: Vec<String> = self
            .find_dependency_indices(at)
            .into_iter()
            .filter_map(|dep| names.get(dep))
            .map(|name| format!("\"{name}\": \"workspace:*\""))
            .collect();
        let name = names.get(at).cloned().unwrap_or_default();
        let manifest = format!(
            concat!(
                "{{\"name\":\"{}\",\"version\":\"1.0.0\",",
                "\"scripts\":{{{}}},\"dependencies\":{{{}}}}}\n"
            ),
            name,
            self.collect_script_entries().join(","),
            deps.join(","),
        );
        fs::write(directory.join("package.json"), manifest)?;
        self.tags.write_tag_file(&directory)?;
        Ok(())
    }
}
