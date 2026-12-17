//! Property tests for the path normaliser.

use bolero::check;
use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use super::*;
use crate::trace::resolution::{PackageResolution, PackageVersion};

const ROOT: &str = "/work/repo";

/// A path component of the letters `a` to `c`, never `node_modules`.
fn generate_part() -> impl ValueGenerator<Output = String> {
    produce::<String>().with().chars('a'..='c').len(1usize..=3)
}

/// Up to four such components.
fn generate_parts() -> impl ValueGenerator<Output = Vec<String>> {
    produce::<Vec<_>>()
        .with()
        .values(generate_part())
        .len(0usize..=4)
}

/// A relative path of up to four such components.
#[derive(Debug, Clone, TypeGenerator)]
struct PlainPath(#[generator(generate_parts())] Vec<String>);

/// A path through pnpm's store to a file of one package.
#[derive(Debug, Clone, TypeGenerator)]
struct StorePath {
    #[generator(generate_part())]
    scope: String,
    #[generator(generate_part())]
    name: String,
    scoped: bool,
    #[generator(generate_part())]
    version: String,
    #[generator(generate_part())]
    peer: String,
    has_peer: bool,
    inside: PlainPath,
}

impl StorePath {
    /// The package name the path was built for.
    fn expect_name(&self) -> String {
        if self.scoped {
            format!("@{}/{}", self.scope, self.name)
        } else {
            self.name.clone()
        }
    }

    /// The version the path was built for.
    fn expect_version(&self) -> String {
        format!("1.{}", self.version)
    }

    /// The absolute path of the file below the repository root.
    fn render_path(&self) -> String {
        let flat = if self.scoped {
            format!("@{}+{}", self.scope, self.name)
        } else {
            self.name.clone()
        };
        let peer = if self.has_peer {
            format!("_{}@2.0.0", self.peer)
        } else {
            String::new()
        };
        format!(
            "{ROOT}/node_modules/.pnpm/{flat}@{}{peer}/node_modules/{}/{}",
            self.expect_version(),
            self.expect_name(),
            self.inside.0.join("/"),
        )
    }
}

#[test]
fn a_file_of_a_pnpm_package_collapses_to_its_name_and_version() {
    check!().with_type::<StorePath>().for_each(|case| {
        let found =
            PathClassifier::new(ROOT).classify_path(&case.render_path());
        let wanted = PackageResolution {
            name: case.expect_name(),
            version: PackageVersion(case.expect_version()),
        };
        assert_eq!(found, PathClass::Resolution(wanted));
    });
}

#[test]
fn a_path_in_the_repository_comes_back_relative() {
    check!().with_type::<PlainPath>().for_each(|case| {
        let absolute = format!("{ROOT}/{}", case.0.join("/"));
        let found = PathClassifier::new(ROOT).classify_path(&absolute);
        assert_eq!(found, PathClass::Repository(RepoPath(case.0.join("/"))));
    });
}

#[test]
fn dots_and_doubled_slashes_do_not_change_the_class() {
    check!().with_type::<(PlainPath, StorePath)>().for_each(
        |(plain, store)| {
            let classifier = PathClassifier::new(ROOT);
            let noisy = |path: &str| path.replace('/', "//./x/..//");
            let plain = format!("{ROOT}/{}", plain.0.join("/"));
            let store = store.render_path();
            assert_eq!(
                classifier.classify_path(&noisy(&plain)),
                classifier.classify_path(&plain)
            );
            assert_eq!(
                classifier.classify_path(&noisy(&store)),
                classifier.classify_path(&store)
            );
        },
    );
}

#[test]
fn a_path_outside_the_repository_stays_absolute_and_normalised() {
    check!().with_type::<PlainPath>().for_each(|case| {
        let parts = std::iter::once("usr".to_owned()).chain(case.0.clone());
        let wanted = format!("/{}", parts.collect::<Vec<_>>().join("/"));
        let noisy = format!("/./usr//{}/", case.0.join("/"));
        let found = PathClassifier::new(ROOT).classify_path(&noisy);
        assert_eq!(found, PathClass::Outside(wanted));
    });
}

#[test]
fn any_other_path_in_node_modules_is_dropped() {
    check!().with_type::<(PlainPath, PlainPath)>().for_each(
        |(before, after)| {
            let absolute = format!(
                "{ROOT}/{}/node_modules/{}",
                before.0.join("/"),
                after.0.join("/")
            );
            let found = PathClassifier::new(ROOT).classify_path(&absolute);
            assert_eq!(found, PathClass::Dropped);
        },
    );
}

#[test]
fn stepping_up_out_of_the_root_leaves_the_repository() {
    let classifier = PathClassifier::new(ROOT);
    assert_eq!(
        classifier.classify_path("/work/repo/../other/file"),
        PathClass::Outside("/work/other/file".to_owned())
    );
    assert_eq!(
        classifier.classify_path("/work/repo/pkg/../a.ts"),
        PathClass::Repository(RepoPath("a.ts".to_owned()))
    );
}
