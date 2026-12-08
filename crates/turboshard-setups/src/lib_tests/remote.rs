//! This module checks remote action references and how a zipball unpacks into
//! the tool cache.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use bolero::check;
use rstest::rstest;
use std::fmt::Write as _;

use super::helpers::archives::zip_archives::{build_archive, build_zipball};
use crate::fetch::RemoteAction;
use crate::{RepoSlug, RepoZipball};
use turboshard_config::ActionRef;

type Files<'a> = &'a [(&'a str, &'a str)];

#[test]
fn a_remote_action_is_pinned_exactly_when_its_ref_is_forty_hex_digits() {
    check!()
        .with_type::<(String, [u8; 20])>()
        .for_each(|(text, bytes)| {
            let hex = bytes.iter().fold(String::new(), |mut out, b| {
                write!(out, "{b:02x}").ok();
                out
            });
            let pinned: Result<ActionRef, _> = format!("o/r/dir@{hex}").parse();
            assert_eq!(
                pinned.map(|a| a.to_string()).ok(),
                Some(format!("o/r/dir@{hex}"))
            );
            let loose: Result<ActionRef, _> = format!("o/r@{text}").parse();
            let full =
                text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit());
            assert_eq!(loose.is_ok(), full);
        });
}

fn assert_tree_holds(target: &Path, files: Files) {
    for (name, bytes) in files {
        assert_eq!(&std::fs::read_to_string(target.join(name)).unwrap(), bytes);
    }
}

fn count_beside(target: &Path) -> usize {
    std::fs::read_dir(target.parent().unwrap()).unwrap().count()
}

#[rstest]
#[case::no_files(&[])]
#[case::an_empty_file(&[("f0", "")])]
#[case::two_files(&[("f0", ""), ("f1", "text")])]
#[case::binary_bytes(&[("f0", "\0\u{ff}\n\r\0"), ("f1", "(\u{c3}")])]
#[case::many_files(&[("f0", "a"), ("f1", "b"), ("f2", "c"), ("f3", "d")])]
#[tokio::test(flavor = "multi_thread")]
async fn an_unpacked_zipball_drops_its_top_directory_and_is_reused(
    #[case] files: Files<'_>,
) {
    let dir = tempfile::tempdir().unwrap();
    let slug: RepoSlug = "o/r".parse().unwrap();
    let at = "a".repeat(40);
    let target =
        RemoteAction::cache_dir(dir.path(), &slug.owner, &slug.name, &at);
    let zipball = build_zipball(files);
    RemoteAction::unpack_zipball(&zipball, &target).unwrap();
    assert_tree_holds(&target, files);
    let remote = RemoteAction {
        slug,
        at,
        zipballs: None,
        tool_cache: Some(dir.path()),
    };
    assert_eq!(remote.ensure_checkout().await.unwrap(), target);
    RemoteAction::unpack_zipball(&zipball, &target).unwrap();
    assert_tree_holds(&target, files);
    assert_eq!(count_beside(&target), 1);
}

#[rstest]
#[case::no_files(&[])]
#[case::one_file(&[("f0", "x")])]
#[case::several_files(&[("f0", "x"), ("f1", ""), ("f2", "\0")])]
fn an_archive_is_never_unpacked_over_a_file(#[case] files: Files<'_>) {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("taken");
    std::fs::write(&target, "file").unwrap();
    assert!(
        RemoteAction::unpack_zipball(&build_zipball(files), &target).is_err()
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "file");
}

#[rstest]
#[case::one_thread_one_file(1, &[("f0", "x")])]
#[case::two_threads_no_files(2, &[])]
#[case::two_threads_several_files(2, &[("f0", "x"), ("f1", ""), ("f2", "\0")])]
#[case::eight_threads_one_file(8, &[("f0", "contended")])]
#[case::eight_threads_many_files(8, &[("f0", "a"), ("f1", "b"), ("f2", "c")])]
fn concurrent_unpacks_of_one_archive_all_succeed_and_leave_one_intact_tree(
    #[case] threads: usize,
    #[case] files: Files<'_>,
) {
    let zip = build_zipball(files);
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("a").join("b");
    let results: Vec<_> = std::thread::scope(|scope| {
        let spawned: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| RemoteAction::unpack_zipball(&zip, &target))
            })
            .collect();
        spawned
            .into_iter()
            .map(std::thread::ScopedJoinHandle::join)
            .collect()
    });
    assert!(results.iter().all(|done| matches!(done, Ok(Ok(())))));
    assert_tree_holds(&target, files);
    assert_eq!(count_beside(&target), 1);
}

#[rstest]
#[case::no_permissions(0o100_000, 0o000)]
#[case::read_only(0o100_444, 0o444)]
#[case::regular(0o100_644, 0o644)]
#[case::executable(0o100_755, 0o755)]
#[case::setuid_dropped(0o104_755, 0o755)]
#[case::sticky_dropped(0o101_777, 0o777)]
#[case::all_special_bits_dropped(0o107_777, 0o777)]
fn unpacked_files_keep_only_their_permission_bits(
    #[case] mode: u32,
    #[case] kept: u32,
) {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("action");
    let archive = build_archive("top", &[("f", &[1], mode)]);
    let zip = RepoZipball(bytes::Bytes::from(archive));
    RemoteAction::unpack_zipball(&zip, &target).unwrap();
    let found = std::fs::metadata(target.join("f")).unwrap();
    assert_eq!(found.permissions().mode() & 0o7777, kept);
}
