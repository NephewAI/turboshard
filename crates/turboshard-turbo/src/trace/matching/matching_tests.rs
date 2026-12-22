//! Properties of matching a trace against the current commit.

use std::collections::BTreeMap;

use bolero::check;
use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

use super::*;
use crate::trace::blob::BlobId;
use crate::trace::format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace, TraceIdentity,
    TraceVersion,
};
use crate::trace::head::HeadView;
use crate::trace::manifest::ManifestFingerprint;
use crate::trace::memory_head::MemoryHead;
use crate::trace::resolution::PackageResolution;
use crate::trace::resolution::PackageVersion;
use std::collections::BTreeSet;

/// The files a generated repository holds, by number.
type Files = BTreeMap<u8, String>;

/// Names the file with number `number`.
fn name_file(number: u8) -> String {
    format!("src/f{number}.ts")
}

/// Builds a head view that holds `files`.
fn build_head(files: &Files) -> MemoryHead {
    files
        .iter()
        .fold(MemoryHead::default(), |head, (number, text)| {
            head.with_file(&name_file(*number), text)
        })
}

/// Builds an empty trace.
fn build_trace() -> Trace {
    Trace {
        version: TraceVersion::One,
        identity: TraceIdentity {
            task: "app#test".parse::<TaskKey>().unwrap(),
            task_hash: None,
            weak_key: None,
            run: RunId(1),
            attempt: RunAttempt(1),
            shard: ShardName::from("s"),
        },
        paths: Vec::new(),
        reads: Vec::new(),
        listings: Vec::new(),
        absent: Vec::new(),
        executables: Vec::new(),
        resolutions: Vec::new(),
        outside: Vec::new(),
        manifests: Vec::new(),
        whole_listings: Vec::new(),
    }
}

/// Interns `path` in the trace and returns its index.
fn intern(trace: &mut Trace, path: &str) -> PathIndex {
    let at = PathIndex::at_position(trace.paths.len());
    trace.paths.push(path.to_owned());
    at
}

/// Builds a trace that read every file of `head` at its current blob id.
fn read_everything(files: &Files, head: &MemoryHead) -> Trace {
    let mut trace = build_trace();
    for number in files.keys() {
        let path = name_file(*number);
        let at = intern(&mut trace, &path);
        trace
            .reads
            .push(FileRead(at, head.find_blob(&path).unwrap()));
    }
    trace
}

/// A context with no own manifest and no installed packages.
fn bare_context() -> MatchContext<'static> {
    MatchContext {
        own_manifest: "app/package.json",
        installed: None,
    }
}

/// A context whose package directory is the listed `src`.
fn inside_context() -> MatchContext<'static> {
    MatchContext {
        own_manifest: "src/package.json",
        installed: None,
    }
}

#[test]
fn a_trace_of_what_the_commit_holds_matches() {
    check!().with_type::<Files>().for_each(|files| {
        let head = build_head(files);
        let trace = read_everything(files, &head);
        let matcher = TraceMatcher::new(&head);
        assert_eq!(matcher.check_trace(&trace, &bare_context()), Ok(()));
    });
}

#[test]
fn an_edited_file_blocks_the_match() {
    check!().with_type::<(Files, u8, String)>().for_each(
        |(files, which, text)| {
            let Some(at) = usize::from(*which).checked_rem(files.len()) else {
                return;
            };
            let Some((number, old)) = files.iter().nth(at) else {
                return;
            };
            let head = build_head(files);
            let trace = read_everything(files, &head);
            let mut edited = files.clone();
            edited.insert(*number, text.clone());
            let now = build_head(&edited);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result.is_ok(), old == text);
            if let Err(miss) = result {
                assert_eq!(miss.kind, MissKind::FileChanged);
            }
        },
    );
}

#[test]
fn a_removed_file_is_an_untracked_read() {
    check!()
        .with_type::<(Files, u8)>()
        .for_each(|(files, which)| {
            let Some(at) = usize::from(*which).checked_rem(files.len()) else {
                return;
            };
            let Some(number) = files.keys().nth(at) else {
                return;
            };
            let head = build_head(files);
            let trace = read_everything(files, &head);
            let mut fewer = files.clone();
            fewer.remove(number);
            let now = build_head(&fewer);
            let miss = TraceMatcher::new(&now)
                .check_trace(&trace, &bare_context())
                .unwrap_err();
            assert_eq!(miss.kind, MissKind::UntrackedRead);
        });
}

#[test]
fn a_listing_matches_only_when_the_names_agree() {
    check!()
        .with_type::<(Files, Files)>()
        .for_each(|(before, after)| {
            if before.is_empty() {
                return;
            }
            let head = build_head(before);
            let mut trace = build_trace();
            let directory = intern(&mut trace, "src");
            let names: Vec<PathIndex> = before
                .keys()
                .map(|number| intern(&mut trace, &format!("f{number}.ts")))
                .collect();
            trace.listings.push(DirectoryListing(directory, names));
            let now = build_head(after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &inside_context());
            assert_eq!(
                result.is_ok(),
                before.keys().collect::<Vec<_>>()
                    == after.keys().collect::<Vec<_>>()
            );
            assert!(
                TraceMatcher::new(&head)
                    .check_trace(&trace, &inside_context())
                    .is_ok()
            );
        });
}

#[test]
fn a_missing_path_blocks_the_match_once_it_exists() {
    check!()
        .with_type::<(Files, u8)>()
        .for_each(|(files, probed)| {
            let mut trace = build_trace();
            let path = name_file(*probed);
            let at = intern(&mut trace, &path);
            trace.absent.push(at);
            let head = build_head(files);
            let result =
                TraceMatcher::new(&head).check_trace(&trace, &bare_context());
            assert_eq!(result.is_ok(), !files.contains_key(probed));
        });
}

#[test]
fn only_system_and_toolchain_reads_outside_the_repository_pass() {
    check!()
        .with_type::<(String, u8)>()
        .for_each(|(tail, root)| {
            let prefixes = [
                "/usr/",
                "/etc/",
                "/nix/store/",
                "/opt/hostedtoolcache/",
                "/tmp/",
                "/home/",
            ];
            let at = usize::from(*root).checked_rem(prefixes.len()).unwrap();
            let prefix = prefixes[at];
            let mut trace = build_trace();
            let at = intern(&mut trace, &format!("{prefix}{tail}"));
            trace.outside.push(at);
            let head = MemoryHead::default();
            let result =
                TraceMatcher::new(&head).check_trace(&trace, &bare_context());
            let system =
                ["/usr/", "/etc/", "/nix/store/", "/opt/hostedtoolcache/"]
                    .contains(&prefix);
            assert_eq!(result.is_ok(), system);
        });
}

#[test]
fn a_loaded_package_must_be_installed_with_the_same_version() {
    check!().with_type::<(String, String, String)>().for_each(
        |(name, version, other)| {
            let loaded = PackageResolution {
                name: name.clone(),
                version: PackageVersion(version.clone()),
            };
            let mut trace = build_trace();
            trace.resolutions.push(loaded.clone());
            let other = PackageResolution {
                name: name.clone(),
                version: PackageVersion(other.clone()),
            };
            let head = MemoryHead::default();
            let matcher = TraceMatcher::new(&head);
            let holds = |installed: BTreeSet<PackageResolution>| {
                let installed = InstalledSets::from(installed);
                let context = MatchContext {
                    installed: Some(&installed),
                    ..bare_context()
                };
                matcher.check_trace(&trace, &context).is_ok()
            };
            assert!(holds(BTreeSet::from([loaded.clone()])));
            assert_eq!(holds(BTreeSet::from([other.clone()])), other == loaded);
            assert!(!holds(BTreeSet::new()));
            assert!(matcher.check_trace(&trace, &bare_context()).is_err());
        },
    );
}

#[test]
fn a_manifest_edit_that_changes_no_resolving_field_does_not_block() {
    let manifest = |version: &str, exports: &str| {
        format!(
            r#"{{"name":"lib","version":"{version}","exports":"{exports}"}}"#
        )
    };
    check!()
        .with_type::<(u8, bool)>()
        .for_each(|(version, same)| {
            let before = manifest("1", "./a.js");
            let exports = if *same { "./a.js" } else { "./b.js" };
            let after = manifest(&version.to_string(), exports);
            let head =
                MemoryHead::default().with_file("libs/x/package.json", &before);
            let mut trace = build_trace();
            let at = intern(&mut trace, "libs/x/package.json");
            trace.reads.push(FileRead(
                at,
                head.find_blob("libs/x/package.json").unwrap(),
            ));
            trace.manifests.push(ManifestRead(
                at,
                ManifestFingerprint::read_manifest(&before).unwrap(),
            ));
            let now =
                MemoryHead::default().with_file("libs/x/package.json", &after);
            let outcome =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(outcome.is_ok(), *same);
        });
}

#[test]
fn a_tasks_own_manifest_counts_in_full() {
    let before = r#"{"name":"app","version":"1"}"#;
    let after = r#"{"name":"app","version":"2"}"#;
    let mut trace = build_trace();
    let at = intern(&mut trace, "app/package.json");
    let old = MemoryHead::default().with_file("app/package.json", before);
    trace
        .reads
        .push(FileRead(at, old.find_blob("app/package.json").unwrap()));
    trace.manifests.push(ManifestRead(
        at,
        ManifestFingerprint::read_manifest(before).unwrap(),
    ));
    let now = MemoryHead::default().with_file("app/package.json", after);
    let miss = TraceMatcher::new(&now)
        .check_trace(&trace, &bare_context())
        .unwrap_err();
    assert_eq!(miss.kind, MissKind::FileChanged);
}

#[rstest::rstest]
#[case::the_root("/", true)]
#[case::dev_itself("/dev", true)]
#[case::an_ancestor_of_the_store("/nix", true)]
#[case::a_prefix_itself("/usr", true)]
#[case::below_a_prefix("/usr/lib/x.so", true)]
#[case::a_lookalike_of_a_prefix("/usrx/lib", false)]
#[case::a_lookalike_of_an_ancestor("/nixos", false)]
#[case::a_sibling_of_a_prefix("/home", false)]
#[case::beside_an_ancestor("/nix/other", false)]
fn a_read_of_an_ancestor_of_a_system_prefix_passes(
    #[case] path: &str,
    #[case] passes: bool,
) {
    let mut trace = build_trace();
    let at = intern(&mut trace, path);
    trace.outside.push(at);
    let head = MemoryHead::default();
    let result = TraceMatcher::new(&head).check_trace(&trace, &bare_context());
    assert_eq!(result.is_ok(), passes, "{result:?}");
}

#[test]
fn git_s_own_directory_in_a_recorded_listing_is_left_out() {
    let head = build_head(&Files::from([(1, "x".to_owned())]));
    let mut trace = build_trace();
    let directory = intern(&mut trace, "src");
    let names = [".git", "f1.ts"].map(|name| intern(&mut trace, name));
    trace
        .listings
        .push(DirectoryListing(directory, names.into()));
    let result = TraceMatcher::new(&head).check_trace(&trace, &bare_context());
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_listing_above_the_package_ignores_entries_nothing_below_was_read() {
    check!()
        .with_type::<(Files, Files)>()
        .for_each(|(before, after)| {
            if before.is_empty() || after.is_empty() {
                return;
            }
            let mut trace = build_trace();
            let directory = intern(&mut trace, "src");
            let names: Vec<PathIndex> = before
                .keys()
                .map(|number| intern(&mut trace, &format!("f{number}.ts")))
                .collect();
            trace.listings.push(DirectoryListing(directory, names));
            let now = build_head(after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result, Ok(()));
        });
}

#[test]
fn a_listing_above_the_package_still_misses_an_entry_read_below_it() {
    check!().with_type::<(Files, Files, u8)>().for_each(
        |(before, after, pick)| {
            if before.is_empty() || after.is_empty() {
                return;
            }
            let at = usize::from(*pick).checked_rem(before.len()).unwrap();
            let read = *before.keys().nth(at).unwrap();
            let mut trace = build_trace();
            let directory = intern(&mut trace, "src");
            let names: Vec<PathIndex> = before
                .keys()
                .map(|number| intern(&mut trace, &format!("f{number}.ts")))
                .collect();
            trace.listings.push(DirectoryListing(directory, names));
            let below = intern(&mut trace, &format!("src/f{read}.ts/inner"));
            trace.absent.push(below);
            let now = build_head(after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            let moved = before.contains_key(&read) != after.contains_key(&read);
            assert_eq!(result.is_err(), moved);
        },
    );
}

#[test]
fn a_listing_inside_the_package_compares_in_full() {
    let head = build_head(&Files::from([(1, "a".to_owned())]));
    let mut trace = build_trace();
    let directory = intern(&mut trace, "app/src");
    let name = intern(&mut trace, "gone.ts");
    trace.listings.push(DirectoryListing(directory, vec![name]));
    let head = head.with_file("app/src/other.ts", "x");
    let result = TraceMatcher::new(&head).check_trace(&trace, &bare_context());
    assert_eq!(result.unwrap_err().kind, MissKind::ListingChanged);
}

#[test]
fn the_lockfile_is_not_an_input() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(before, after)| {
            let was = MemoryHead::default().with_file("pnpm-lock.yaml", before);
            let mut trace = build_trace();
            let at = intern(&mut trace, "pnpm-lock.yaml");
            trace
                .reads
                .push(FileRead(at, was.find_blob("pnpm-lock.yaml").unwrap()));
            let now = MemoryHead::default().with_file("pnpm-lock.yaml", after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result, Ok(()));
        });
}

#[rstest::rstest]
#[case::overrides(
    "packages:\n  - a\noverrides:\n  x: 1\n",
    "packages:\n  - a\noverrides:\n  x: 2\n",
    true
)]
#[case::catalog(
    "packages:\n  - a\ncatalog:\n  x: 1\n",
    "packages:\n  - a\ncatalog:\n  x: 2\n",
    true
)]
#[case::patched(
    "patchedDependencies:\n  x: p1\n",
    "patchedDependencies:\n  x: p2\n",
    true
)]
#[case::packages("packages:\n  - a\n", "packages:\n  - a\n  - b\n", false)]
#[case::build_allowance(
    "allowBuilds:\n  x: true\n",
    "allowBuilds:\n  x: false\n",
    false
)]
#[case::an_unknown_setting(
    "packages:\n  - a\nfoo: 1\n",
    "packages:\n  - a\nfoo: 2\n",
    false
)]
fn the_workspace_file_counts_as_changed_only_by_the_settings_that_matter(
    #[case] before: &str,
    #[case] after: &str,
    #[case] holds: bool,
) {
    let was = MemoryHead::default().with_file("pnpm-workspace.yaml", before);
    let mut trace = build_trace();
    let at = intern(&mut trace, "pnpm-workspace.yaml");
    trace
        .reads
        .push(FileRead(at, was.find_blob("pnpm-workspace.yaml").unwrap()));
    trace.manifests.push(ManifestRead(
        at,
        ManifestFingerprint::read_workspace(before).unwrap(),
    ));
    let now = MemoryHead::default().with_file("pnpm-workspace.yaml", after);
    let result = TraceMatcher::new(&now).check_trace(&trace, &bare_context());
    assert_eq!(result.is_ok(), holds, "{result:?}");
}

/// Builds a trace that listed `src` with the entries of `before` and probed a
/// path below each entry of `before` that `read` keeps.
fn list_with_reads_below(
    before: &Files,
    read: impl Fn(&u8) -> bool,
    whole: bool,
) -> Trace {
    let mut trace = build_trace();
    let directory = intern(&mut trace, "src");
    let names: Vec<PathIndex> = before
        .keys()
        .map(|number| intern(&mut trace, &format!("f{number}.ts")))
        .collect();
    trace.listings.push(DirectoryListing(directory, names));
    before
        .keys()
        .filter(|number| read(number))
        .for_each(|number| {
            let below = intern(&mut trace, &format!("src/f{number}.ts/x"));
            trace.absent.push(below);
        });
    if whole {
        trace.whole_listings.push(directory);
    }
    trace
}

#[test]
fn a_whole_listing_above_the_package_misses_a_new_entry() {
    check!()
        .with_type::<(Files, u8)>()
        .for_each(|(before, extra)| {
            if before.is_empty() || before.contains_key(extra) {
                return;
            }
            let trace = list_with_reads_below(before, |_| true, true);
            let mut after = before.clone();
            after.insert(*extra, "x".to_owned());
            let now = build_head(&after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result.unwrap_err().kind, MissKind::ListingChanged);
        });
}

#[test]
fn a_partly_read_listing_above_the_package_holds_with_a_new_entry() {
    check!()
        .with_type::<(Files, u8)>()
        .for_each(|(before, extra)| {
            if before.len() < 2 || before.contains_key(extra) {
                return;
            }
            let first = *before.keys().next().unwrap();
            let trace = list_with_reads_below(before, |n| *n == first, false);
            let mut after = before.clone();
            after.insert(*extra, "x".to_owned());
            let now = build_head(&after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result, Ok(()));
        });
}

#[rstest::rstest]
#[case::corepack_pnpm(
    "/home/runner/.cache/node/corepack/v1/pnpm/12.27.0/a",
    true
)]
#[case::vitest_state("/home/runner/.local/share/vitest/token", true)]
#[case::another_cache("/home/runner/.cache/node/other/a", false)]
fn a_read_of_tool_state_under_any_home_passes(
    #[case] path: &str,
    #[case] passes: bool,
) {
    let mut trace = build_trace();
    let at = intern(&mut trace, path);
    trace.outside.push(at);
    let head = MemoryHead::default();
    let result = TraceMatcher::new(&head).check_trace(&trace, &bare_context());
    assert_eq!(result.is_ok(), passes);
}

/// A head that counts the files read, over `MemoryHead`.
#[derive(Default)]
struct CountingHead {
    inner: MemoryHead,
    reads: std::cell::Cell<usize>,
}

impl HeadView for CountingHead {
    fn find_blob(&self, path: &str) -> Option<BlobId> {
        self.inner.find_blob(path)
    }

    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>> {
        self.inner.list_names(directory)
    }

    fn read_text(&self, path: &str) -> Option<String> {
        self.reads.set(self.reads.get().saturating_add(1));
        self.inner.read_text(path)
    }
}

#[rstest]
#[case::a_source_file_is_not_read("src/a.ts", true, 0)]
#[case::a_manifest_without_a_fingerprint_is_not_read(
    "lib/package.json",
    false,
    0
)]
#[case::the_own_manifest_is_not_read("app/package.json", true, 0)]
#[case::another_manifest_is_read("lib/package.json", true, 1)]
#[case::the_workspace_file_is_read("pnpm-workspace.yaml", true, 1)]
fn only_a_file_whose_change_can_be_judged_is_read(
    #[case] path: &str,
    #[case] fingerprinted: bool,
    #[case] reads: usize,
) {
    let head = CountingHead {
        inner: MemoryHead::default().with_file(path, "{}"),
        ..CountingHead::default()
    };
    let mut trace = build_trace();
    let at = intern(&mut trace, path);
    trace.reads.push(FileRead(at, BlobId::hash_bytes(b"old")));
    if fingerprinted {
        let print = ManifestFingerprint::from_rest("x".to_owned());
        trace.manifests.push(ManifestRead(at, print));
    }
    let matched = TraceMatcher::new(&head).check_trace(&trace, &bare_context());
    assert!(matched.is_err());
    assert_eq!(head.reads.get(), reads);
}
