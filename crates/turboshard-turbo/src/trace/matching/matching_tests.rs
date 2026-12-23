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
use crate::trace::link_read::{LinkBase, LinkRead};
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
        version: TraceVersion::Three,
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
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: Vec::new(),
        runner_manifest: None,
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

#[test]
fn a_trace_of_what_the_commit_holds_matches() {
    check!().with_type::<Files>().for_each(|files| {
        let head = build_head(files);
        let trace = read_everything(files, &head);
        let matcher = TraceMatcher::new(&head);
        assert_eq!(matcher.check_trace(&trace, None), Ok(()));
    });
}

#[rstest]
#[case::the_same(&["src/a.ts", "src/sub/x"], true)]
#[case::another_directory(&["src/a.ts", "src/sub/x", "src/new/x"], true)]
#[case::no_directory(&["src/a.ts"], true)]
#[case::another_file(&["src/a.ts", "src/b.ts"], false)]
#[case::a_file_in_place_of_a_directory(&["src/a.ts", "src/sub"], false)]
#[case::a_directory_named_as_a_file(&["src/a.ts", "src/b.ts/x"], false)]
#[case::no_such_file(&["src/sub/x"], false)]
#[case::nothing(&["x"], false)]
fn a_searched_directory_matches_a_commit_with_the_same_files(
    #[case] files: &[&str],
    #[case] matches: bool,
) {
    let mut trace = build_trace();
    let directory = intern(&mut trace, "src");
    let names = vec![intern(&mut trace, "a.ts")];
    trace.searched.push(DirectoryListing(directory, names));
    let head = files.iter().fold(MemoryHead::default(), |head, file| {
        head.with_file(file, "x")
    });
    let checked = TraceMatcher::new(&head).check_trace(&trace, None);
    assert_eq!(checked.is_ok(), matches);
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
            let result = TraceMatcher::new(&now).check_trace(&trace, None);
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
                .check_trace(&trace, None)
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
            let result = TraceMatcher::new(&now).check_trace(&trace, None);
            assert_eq!(
                result.is_ok(),
                before.keys().collect::<Vec<_>>()
                    == after.keys().collect::<Vec<_>>()
            );
            assert!(TraceMatcher::new(&head).check_trace(&trace, None).is_ok());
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
            let result = TraceMatcher::new(&head).check_trace(&trace, None);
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
                matcher.check_trace(&trace, Some(&installed)).is_ok()
            };
            assert!(holds(BTreeSet::from([loaded.clone()])));
            assert_eq!(holds(BTreeSet::from([other.clone()])), other == loaded);
            assert!(!holds(BTreeSet::new()));
            assert!(matcher.check_trace(&trace, None).is_err());
        },
    );
}

#[test]
fn a_loaded_package_that_a_followed_link_leads_to_needs_no_install() {
    check!().with_type::<(PackageResolution, bool)>().for_each(
        |(loaded, linked)| {
            let mut trace = build_trace();
            trace.resolutions.push(loaded.clone());
            let answer = linked.then(|| "the lockfile's id".to_owned());
            trace.links.push(LinkRead {
                from: LinkBase::WholeLockfile,
                name: "*".to_owned(),
                answer,
            });
            let head = MemoryHead::default();
            let checked = TraceMatcher::new(&head)
                .check_trace(&trace, Some(&InstalledSets::default()));
            assert_eq!(checked.is_ok(), *linked);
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
    let result = TraceMatcher::new(&head).check_trace(&trace, None);
    assert!(result.is_ok(), "{result:?}");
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
            let result = TraceMatcher::new(&now).check_trace(&trace, None);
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
        .check_trace(&trace, None)
        .unwrap_err();
    assert_eq!(miss.kind, MissKind::FileChanged);
}
