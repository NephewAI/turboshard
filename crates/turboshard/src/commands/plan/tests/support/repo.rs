//! A workspace written to disk.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::Failure;
use super::git::Git;
use super::workspace::{CONFIG, Workspace};

/// The turbo.json every workspace shares.
const TURBO_JSON: &str = concat!(
    r#"{"tasks":{"#,
    r#""build":{"dependsOn":["^build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]},"#,
    r#""test":{"dependsOn":["build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]}"#,
    r#"}}"#,
);

/// The root package.json, which pins the linked turbo.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

impl Workspace {
    /// Writes the workspace under `root` as case `id`, and commits it.
    pub(super) fn write_into(
        &self,
        root: &Path,
        id: usize,
    ) -> Result<(), Failure> {
        let names: Vec<String> = (0..self.packages.len())
            .map(|n| format!("c{id}-p{n}"))
            .collect();
        fs::create_dir_all(root.join(".github"))?;
        let files = [
            (".gitignore", ".turbo\n.turboshard\nout\nnode_modules\n"),
            ("package.json", ROOT),
            ("turbo.json", TURBO_JSON),
            (".github/turboshard.yml", CONFIG),
            (
                "pnpm-workspace.yaml",
                "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
            ),
        ];
        for (name, text) in files {
            fs::write(root.join(name), text)?;
        }
        fs::write(root.join("pnpm-lock.yaml"), Self::lockfile(names.len()))?;
        for (n, package) in self.packages.iter().enumerate() {
            package.write(root, n, &names)?;
        }
        Git::run(root, &["init", "-q", "-b", "main"])?;
        Git::commit(root)
    }

    /// A pnpm lockfile with no external dependencies.
    fn lockfile(packages: usize) -> String {
        let mut text =
            String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
        for n in 0..packages {
            write!(text, "\n  packages/p{n}: {{}}\n").ok();
        }
        text
    }
}
