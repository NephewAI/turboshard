//! Properties of matching a trace against the current commit.

use std::collections::BTreeMap;

use bolero::check;
use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

use super::*;
use crate::trace::format::{
    DirectoryListing, FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
use crate::trace::head::HeadView;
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
        hidden: Vec::new(),
        links: Vec::new(),
        executables: Vec::new(),
        resolutions: Vec::new(),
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

/// A context with no installed packages.
fn bare_context() -> MatchContext<'static> {
    MatchContext { installed: None }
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
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(
                result.is_ok(),
                before.keys().collect::<Vec<_>>()
                    == after.keys().collect::<Vec<_>>()
            );
            assert!(
                TraceMatcher::new(&head)
                    .check_trace(&trace, &bare_context())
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
fn a_listing_anywhere_misses_any_entry_that_came_or_went() {
    check!().with_type::<(Files, Files, bool)>().for_each(
        |(before, after, listed_below)| {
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
            if *listed_below {
                let below = intern(&mut trace, "src/none/x");
                trace.absent.push(below);
            }
            let now = build_head(after);
            let result =
                TraceMatcher::new(&now).check_trace(&trace, &bare_context());
            assert_eq!(result.is_ok(), before.keys().eq(after.keys()));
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

#[rstest]
#[case::another_packages_version(
    "libs/x/package.json",
    r#"{"name":"x","version":"1"}"#,
    r#"{"name":"x","version":"2"}"#
)]
#[case::the_own_manifest(
    "app/package.json",
    r#"{"name":"app","version":"1"}"#,
    r#"{"name":"app","version":"2"}"#
)]
#[case::the_workspace_catalog(
    "pnpm-workspace.yaml",
    "catalog:\n  x: 1\n",
    "catalog:\n  x: 2\n"
)]
fn any_edit_of_a_read_manifest_blocks_the_match(
    #[case] path: &str,
    #[case] before: &str,
    #[case] after: &str,
) {
    let was = MemoryHead::default().with_file(path, before);
    let mut trace = build_trace();
    let at = intern(&mut trace, path);
    trace.reads.push(FileRead(at, was.find_blob(path).unwrap()));
    let now = MemoryHead::default().with_file(path, after);
    let miss = TraceMatcher::new(&now)
        .check_trace(&trace, &bare_context())
        .unwrap_err();
    assert_eq!(miss.kind, MissKind::FileChanged);
}
