//! One package of a generated workspace.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::Failure;

/// Whether a package defines a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in crate::commands::plan::tests) enum Script {
    /// A script that takes a moment and writes its output.
    Pass,
    /// No script.
    Missing,
}

/// One package of a workspace.
#[derive(Debug, Clone, TypeGenerator)]
pub(in crate::commands::plan::tests) struct Package {
    /// Bit `n` depends on package `n`, when that comes earlier.
    #[generator(0..8u8)]
    pub(super) links: u8,
    /// The `build` script.
    pub(super) build: Script,
    /// The `test` script.
    pub(super) test: Script,
}

impl Script {
    /// The package.json script, when there is one.
    fn find_package_text(self, name: &str) -> Option<String> {
        matches!(self, Self::Pass).then(|| {
            format!("sleep 0.05; mkdir -p out && echo {name} > out/{name}.txt")
        })
    }
}

impl Package {
    /// The earlier packages this one depends on.
    pub(super) fn find_deps_at(&self, at: usize) -> Vec<usize> {
        [1u8, 2, 4]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| self.links & **bit != 0)
            .map(|(n, _)| n)
            .collect()
    }

    /// The package.json text.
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
    pub(super) fn write_package_files(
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
