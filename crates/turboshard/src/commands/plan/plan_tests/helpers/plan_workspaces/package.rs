//! Test code for one package of a generated workspace.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::Failure;

/// Whether a package defines a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum ScriptPresence {
    /// A script that takes a moment and writes its output.
    Pass,
    /// The package defines no script.
    Missing,
}

/// One package of a generated workspace.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct WorkspacePackage {
    /// Bit `n` is set when this package depends on package `n`, which comes
    /// earlier.
    #[generator(0..8u8)]
    pub(crate) links: u8,
    /// Whether the package defines a `build` script.
    pub(crate) build: ScriptPresence,
    /// Whether the package defines a `test` script.
    pub(crate) test: ScriptPresence,
}

impl ScriptPresence {
    /// Gives the `package.json` script, when there is one.
    fn find_package_text(self, name: &str) -> Option<String> {
        matches!(self, Self::Pass).then(|| {
            format!("sleep 0.05; mkdir -p out && echo {name} > out/{name}.txt")
        })
    }
}

impl WorkspacePackage {
    /// Lists the earlier packages that this package depends on.
    pub(crate) fn find_deps_at(&self, at: usize) -> Vec<usize> {
        [1u8, 2, 4]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| self.links & **bit != 0)
            .map(|(n, _)| n)
            .collect()
    }

    /// Gives the text of `package.json`.
    fn build_manifest(&self, at: usize, names: &[String]) -> String {
        let scripts: Vec<String> = [("build", self.build), ("test", self.test)]
            .into_iter()
            .filter_map(|(name, script)| {
                Some(format!(
                    "\"{name}\": \"{}\"",
                    script.find_package_text(name)?
                ))
            })
            .collect();
        let dependency = |name: &String| format!("\"{name}\": \"workspace:*\"");
        let deps: Vec<String> = self
            .find_deps_at(at)
            .into_iter()
            .filter_map(|dep| names.get(dep))
            .map(dependency)
            .collect();
        let name = names.get(at).cloned().unwrap_or_default();
        format!(
            "{{\"name\":\"{name}\",\"version\":\"1.0.0\",\
             \"scripts\":{{{}}},\"dependencies\":{{{}}}}}\n",
            scripts.join(","),
            deps.join(","),
        )
    }

    /// Writes the package's manifest and one source file.
    pub(crate) fn write_package_files(
        &self,
        root: &Path,
        at: usize,
        names: &[String],
    ) -> Result<(), Failure> {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), format!("package {at}\n"))?;
        fs::write(
            directory.join("package.json"),
            self.build_manifest(at, names),
        )?;
        Ok(())
    }
}
