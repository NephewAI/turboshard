//! The two-package workspace, with one script asleep.

use std::fs;
use std::path::Path;

use super::init_and_commit;

/// The text of the root `package.json`.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The text of the pnpm lockfile.
const LOCK: &str = concat!(
    "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n\n",
    "  packages/p0: {}\n\n  packages/p1: {}\n",
);

/// The text of `turbo.json`.
const TURBO: &str = concat!(
    r#"{"tasks":{"build":{"dependsOn":["^build"]},"#,
    r#""test":{"dependsOn":["build"]}}}"#,
);

/// The text of the turboshard config file.
const CONFIG: &str = concat!(
    "tasks: [build, test]\n",
    "pools:\n  linux:\n    runs-on: ubuntu-latest\n    has: [linux]\n",
);

/// The files at the workspace root, by path relative to it.
const ROOT_FILES: [(&str, &str); 6] = [
    (".gitignore", ".turbo\nout\nnode_modules\n"),
    ("package.json", ROOT),
    (
        "pnpm-workspace.yaml",
        "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
    ),
    ("pnpm-lock.yaml", LOCK),
    ("turbo.json", TURBO),
    (".github/turboshard.yml", CONFIG),
];

/// The two-package workspace, with one script asleep.
pub struct SleepyWorkspace {
    /// The number of the package whose script sleeps.
    pub package: u8,
    /// The name of the script that sleeps.
    pub script: &'static str,
}

impl SleepyWorkspace {
    /// Writes and commits the workspace, where the slow script records its
    /// process id.
    pub fn write(&self, root: &Path, pidfile: &Path) -> eyre::Result<()> {
        fs::create_dir_all(root.join(".github"))?;
        ROOT_FILES
            .iter()
            .try_for_each(|(name, text)| fs::write(root.join(name), text))?;
        (0..2u8).try_for_each(|package| {
            self.write_package(root, package, pidfile)
        })?;
        Ok(init_and_commit(root)?)
    }

    /// Returns the script of a package, which sleeps for the slow package and
    /// then writes its process id.
    fn build_script(&self, package: u8, name: &str, pidfile: &Path) -> String {
        if (self.package, self.script) == (package, name) {
            let pid = pidfile.display();
            format!("echo $$ > {pid}; exec sleep 600")
        } else {
            "true".to_owned()
        }
    }

    /// Writes one package with its manifest and a source file.
    fn write_package(
        &self,
        root: &Path,
        package: u8,
        pidfile: &Path,
    ) -> eyre::Result<()> {
        let directory = root.join("packages").join(format!("p{package}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), "x\n")?;
        let dependencies = if package == 1 {
            serde_json::json!({ "slow-p0": "workspace:*" })
        } else {
            serde_json::json!({})
        };
        let build = self.build_script(package, "build", pidfile);
        let test = self.build_script(package, "test", pidfile);
        let manifest = serde_json::json!({
            "name": format!("slow-p{package}"),
            "version": "1.0.0",
            "scripts": { "build": build, "test": test },
            "dependencies": dependencies,
        });
        Ok(fs::write(
            directory.join("package.json"),
            manifest.to_string(),
        )?)
    }
}
