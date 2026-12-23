//! The packages of a fixture workspace and the files that describe them.

use std::fs;
use std::path::Path;

/// How a package's script ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScriptKind {
    /// The script succeeds.
    Pass,
    /// The script prints a failure line and exits with code 1.
    Fail,
    /// The script sleeps for eight seconds, then succeeds.
    Slow,
    /// The script logs `start`, sleeps, logs `end` and succeeds.
    Logged,
    /// The package defines no such script.
    Missing,
}

impl ScriptKind {
    /// Returns the `package.json` script text, when the package has the script.
    fn script_text(self, name: &str) -> Option<String> {
        match self {
            Self::Pass => Some(format!(
                "mkdir -p out && echo {name} $$ $(date +%s%N) > out/{name}.txt"
            )),
            Self::Fail => Some("echo FAIL boom; exit 1".to_owned()),
            // Outlasts a failure and its cancel in a loaded coverage build.
            Self::Slow => Some(format!(
                "sleep 8 && mkdir -p out && echo {name} > out/{name}.txt"
            )),
            Self::Logged => Some(format!(
                "mkdir -p ../../out out && echo start >> ../../out/log && \
                 sleep 1.5 && echo end >> ../../out/log && \
                 echo {name} > out/{name}.txt"
            )),
            Self::Missing => None,
        }
    }
}

/// Where an edit to a package lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditPlace {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file that no task lists as an input.
    Outside,
}

impl EditPlace {
    /// Appends a line to the file that this place names in package `at` under
    /// `root`, without committing it.
    pub(crate) fn edit_package(self, root: &Path, at: usize) {
        let package_dir = root.join("packages").join(format!("p{at}"));
        let file = match self {
            Self::Input => package_dir.join("src").join("index.txt"),
            Self::Outside => package_dir.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file).expect("the file to edit");
        text.push_str("edited\n");
        fs::write(file, text).expect("the edit");
    }
}

/// One package of a fixture workspace.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PackageSpec {
    /// How the `build` script ends.
    build: ScriptKind,
    /// How the `test` script ends.
    test: ScriptKind,
    /// The indices of the earlier packages that this one depends on.
    deps: &'static [usize],
    /// The tags that the package's `turbo.json` gives its tasks, if it has
    /// one.
    tags: &'static [&'static str],
}

/// A package whose `build` and `test` pass.
pub(crate) const PASSING: PackageSpec = PackageSpec {
    build: ScriptKind::Pass,
    test: ScriptKind::Pass,
    deps: &[],
    tags: &[],
};

/// A package whose `build` fails.
pub(crate) const FAILING_BUILD: PackageSpec = PackageSpec {
    build: ScriptKind::Fail,
    ..PASSING
};

/// A package whose `test` fails.
pub(crate) const FAILING_TEST: PackageSpec = PackageSpec {
    test: ScriptKind::Fail,
    ..PASSING
};

/// A package whose `build` takes three seconds.
pub(crate) const SLOW_BUILD: PackageSpec = PackageSpec {
    build: ScriptKind::Slow,
    ..PASSING
};

/// A package whose `build` appends its start and end to `out/log` at the root.
pub(crate) const LOGGED_BUILD: PackageSpec = PackageSpec {
    build: ScriptKind::Logged,
    ..PASSING
};

/// A package that defines no scripts.
pub(crate) const SCRIPTLESS: PackageSpec = PackageSpec {
    build: ScriptKind::Missing,
    test: ScriptKind::Missing,
    ..PASSING
};

/// Returns three passing packages where each depends on the one before.
pub(crate) fn build_chain() -> Vec<PackageSpec> {
    vec![
        PASSING,
        PASSING.with_dependencies(&[0]),
        PASSING.with_dependencies(&[1]),
    ]
}

/// Returns three passing packages where the last depends on the first two.
pub(crate) fn build_fan_in() -> Vec<PackageSpec> {
    vec![PASSING, PASSING, PASSING.with_dependencies(&[0, 1])]
}

impl PackageSpec {
    /// Returns the package with the given earlier packages as dependencies.
    pub(crate) const fn with_dependencies(
        self,
        deps: &'static [usize],
    ) -> Self {
        Self { deps, ..self }
    }

    /// Returns the package with a `turbo.json` that carries these tags.
    pub(crate) const fn with_tags(self, tags: &'static [&'static str]) -> Self {
        Self { tags, ..self }
    }

    /// Returns the tasks that the package defines.
    pub(crate) fn list_tasks(&self) -> Vec<&'static str> {
        [("build", self.build), ("test", self.test)]
            .into_iter()
            .filter(|(_, kind)| *kind != ScriptKind::Missing)
            .map(|(task, _)| task)
            .collect()
    }

    /// Returns the `"name": "command"` entries of the scripts that the package
    /// has.
    fn render_scripts(&self) -> String {
        [("build", self.build), ("test", self.test)]
            .into_iter()
            .filter_map(|(name, kind)| {
                kind.script_text(name)
                    .map(|text| format!("\"{name}\": \"{text}\""))
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Writes the package's manifest, sources and `turbo.json` as package `at`
    /// of the workspace whose packages are named `names`.
    pub(crate) fn write_package_dir(
        &self,
        root: &Path,
        at: usize,
        names: &[String],
    ) {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src")).expect("package dirs");
        fs::write(
            directory.join("src").join("index.txt"),
            format!("package {at}\n"),
        )
        .expect("source file");
        fs::write(directory.join("NOTES.md"), "notes\n").expect("notes file");
        let deps = self
            .deps
            .iter()
            .map(|dep| format!("\"{}\": \"workspace:*\"", names[*dep]))
            .collect::<Vec<_>>()
            .join(",");
        let manifest = format!(
            concat!(
                "{{\"name\":\"{}\",\"version\":\"1.0.0\",",
                "\"scripts\":{{{}}},\"dependencies\":{{{}}}}}\n"
            ),
            names[at],
            self.render_scripts(),
            deps,
        );
        fs::write(directory.join("package.json"), manifest).expect("manifest");
        if !self.tags.is_empty() {
            let tags = format!("{:?}", self.tags);
            let json = format!(r#"{{"extends":["//"],"tags":{tags}}}"#);
            fs::write(directory.join("turbo.json"), json).expect("turbo.json");
        }
    }
}
