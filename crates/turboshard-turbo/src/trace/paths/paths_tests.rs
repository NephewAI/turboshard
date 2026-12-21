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

#[rstest::rstest]
#[case::the_state_file(
    "/home/me/.local/share/vitest/.vitest-secret-token",
    true
)]
#[case::the_state_directory("/home/me/.local/share/vitest", true)]
#[case::a_deeper_file("/home/me/.local/share/vitest//a/../b/c", true)]
#[case::another_tool("/home/me/.local/share/other/x", false)]
#[case::a_lookalike("/home/me/.local/share/vitest-x/x", false)]
#[case::the_parent("/home/me/.local/share", false)]
#[case::another_home("/home/you/.local/share/vitest/x", false)]
#[case::a_corepack_pnpm(
    "/home/me/.cache/node/corepack/v1/pnpm/12.27.0/dist/pnpm.cjs",
    true
)]
#[case::another_cache("/home/me/.cache/node/other/x", false)]
fn only_tool_state_under_home_is_dropped(
    #[case] path: &str,
    #[case] dropped: bool,
) {
    let classifier =
        PathClassifier::new(ROOT).with_environment(Some("/home/me/"), None);
    assert_eq!(
        classifier.classify_path(path) == PathClass::Dropped,
        dropped
    );
}

#[test]
fn no_home_drops_nothing() {
    let classifier = PathClassifier::new(ROOT).with_environment(None, None);
    assert_eq!(
        classifier.classify_path("/.local/share/vitest/x"),
        PathClass::Outside("/.local/share/vitest/x".to_owned())
    );
}

#[rstest::rstest]
#[case::a_dependency_link(
    "node_modules/.pnpm/magicast@0.5.5/node_modules/@babel/parser/lib/a.js",
    PathClass::Dropped
)]
#[case::the_package_itself(
    "node_modules/.pnpm/magicast@0.5.5/node_modules/magicast/a.js",
    PathClass::Resolution(PackageResolution {
        name: "magicast".to_owned(),
        version: PackageVersion("0.5.5".to_owned()),
    })
)]
fn a_package_linked_inside_another_store_directory_is_not_that_version(
    #[case] below_root: &str,
    #[case] wanted: PathClass,
) {
    let found = PathClassifier::new(ROOT)
        .classify_path(&format!("{ROOT}/{below_root}"));
    assert_eq!(found, wanted);
}

#[rstest::rstest]
#[case::the_tool_cache_itself(
    Some("/home/runner/_work/_tool"),
    "/home/runner/_work/_tool",
    "/opt/hostedtoolcache"
)]
#[case::a_node_binary(
    Some("/home/runner/_work/_tool/"),
    "/home/runner/_work/_tool/node/24.2.0/x64/bin/node",
    "/opt/hostedtoolcache/node/24.2.0/x64/bin/node"
)]
#[case::a_lookalike(
    Some("/home/runner/_work/_tool"),
    "/home/runner/_work/_tool-x/node",
    "/home/runner/_work/_tool-x/node"
)]
#[case::the_parent(
    Some("/home/runner/_work/_tool"),
    "/home/runner/_work",
    "/home/runner/_work"
)]
#[case::the_hosted_cache_already(
    Some("/opt/hostedtoolcache"),
    "/opt/hostedtoolcache/node/x",
    "/opt/hostedtoolcache/node/x"
)]
#[case::no_tool_cache(
    None,
    "/home/runner/_work/_tool/node",
    "/home/runner/_work/_tool/node"
)]
fn a_read_under_the_tool_cache_is_recorded_under_the_hosted_one(
    #[case] tool_cache: Option<&str>,
    #[case] path: &str,
    #[case] wanted: &str,
) {
    let classifier =
        PathClassifier::new(ROOT).with_environment(None, tool_cache);
    assert_eq!(
        classifier.classify_path(path),
        PathClass::Outside(wanted.to_owned())
    );
}

#[rstest::rstest]
#[case::the_filesystem_root("/", PathClass::Dropped)]
#[case::the_parent("/work", PathClass::Dropped)]
#[case::a_sibling("/work/other", PathClass::Outside("/work/other".to_owned()))]
#[case::a_lookalike("/wor", PathClass::Outside("/wor".to_owned()))]
fn the_directories_above_the_root_are_dropped(
    #[case] path: &str,
    #[case] wanted: PathClass,
) {
    assert_eq!(PathClassifier::new(ROOT).classify_path(path), wanted);
}
