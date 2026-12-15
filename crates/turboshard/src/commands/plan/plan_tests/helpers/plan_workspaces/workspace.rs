//! Small pnpm workspaces written to disk and committed.

use std::fs;
use std::path::Path;

use crate::commands::commands_tests::helpers::{PnpmRoot, init_and_commit};
use crate::lib_tests::helpers::mock_github::MockGithub;

/// The config that every workspace shares.
pub(crate) const CONFIG: &str = concat!(
    "tasks: [build, test]\n",
    "pools: { box: { runs-on: ubuntu-latest } }\n",
);

const TURBO_JSON: &str = concat!(
    r#"{"tasks":{"#,
    r#""build":{"dependsOn":["^build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]},"#,
    r#""test":{"dependsOn":["build"],"#,
    r#""inputs":["src/**","package.json"],"outputs":["out/**"]}"#,
    r#"}}"#,
);

/// A package: the earlier packages it depends on and the scripts it has.
pub(crate) struct Package {
    deps: &'static [usize],
    scripts: &'static [&'static str],
}

/// The packages of a workspace, each depending on earlier ones.
pub(crate) struct PlanWorkspace(&'static [Package]);

const BOTH: &[&str] = &["build", "test"];

/// One package with a `build` and a `test` script.
pub(crate) const SINGLE: PlanWorkspace = PlanWorkspace(&[Package {
    deps: &[],
    scripts: BOTH,
}]);

/// Three packages in a chain; the middle one has no `test` script.
pub(crate) const CHAIN: PlanWorkspace = PlanWorkspace(&[
    Package {
        deps: &[],
        scripts: BOTH,
    },
    Package {
        deps: &[0],
        scripts: &["build"],
    },
    Package {
        deps: &[1],
        scripts: BOTH,
    },
]);

/// A library with no scripts that `p1` uses, a package `p3` that uses `p1`, and
/// a separate package `p2`.
pub(crate) const FORK: PlanWorkspace = PlanWorkspace(&[
    Package {
        deps: &[],
        scripts: &[],
    },
    Package {
        deps: &[0],
        scripts: BOTH,
    },
    Package {
        deps: &[],
        scripts: BOTH,
    },
    Package {
        deps: &[1],
        scripts: BOTH,
    },
]);

impl PlanWorkspace {
    /// Writes the workspace under `root` as case `id` and commits it.
    pub(crate) fn write_into(&self, root: &Path, id: usize) {
        let names: Vec<String> = (0..self.0.len())
            .map(|at| MockGithub(id).package_name(at))
            .collect();
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config: CONFIG,
            packages: names.len(),
        };
        shared.write_shared_files(root).expect("write shared files");
        for (at, package) in self.0.iter().enumerate() {
            let directory = root.join(format!("packages/p{at}"));
            fs::create_dir_all(directory.join("src")).expect("make src");
            let source = directory.join("src/index.txt");
            fs::write(source, format!("package {at}\n")).expect("write source");
            let manifest = package.manifest(&names, at);
            fs::write(directory.join("package.json"), manifest)
                .expect("write manifest");
        }
        init_and_commit(root).expect("commit the workspace");
    }
}

impl Package {
    fn manifest(&self, names: &[String], at: usize) -> String {
        let script = |name: &&str| {
            format!(
                "\"{name}\":\"sleep 0.05; mkdir -p out && echo {name} > \
                 out/{name}.txt\""
            )
        };
        let scripts: Vec<_> = self.scripts.iter().map(script).collect();
        let dep = |dep: &usize| format!("\"{}\":\"workspace:*\"", names[*dep]);
        let deps: Vec<_> = self.deps.iter().map(dep).collect();
        format!(
            "{{\"name\":\"{}\",\"version\":\"1.0.0\",\"scripts\":{{{}}},\
             \"dependencies\":{{{}}}}}\n",
            names[at],
            scripts.join(","),
            deps.join(","),
        )
    }
}
