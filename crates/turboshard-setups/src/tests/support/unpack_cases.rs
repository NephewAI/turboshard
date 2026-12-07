//! This module checks files in a zipball that are unpacked and reused.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::zip_archives::{
    NumberedFile, build_archive, build_numbered_zipball, list_expected_entries,
};
use crate::fetch::RemoteAction;
use crate::{RepoSlug, RepoZipball};

/// Unpacks `files` into `target` and reads each entry back.
fn unpack_and_check(files: &[NumberedFile], target: &Path) -> io::Result<()> {
    RemoteAction::unpack_zipball(&build_numbered_zipball(files), target)?;
    list_expected_entries(files)
        .into_iter()
        .try_for_each(|(name, bytes)| {
            assert_eq!(std::fs::read(target.join(&name))?, bytes);
            Ok::<(), io::Error>(())
        })
}

/// Unpacks a zipball of `files`, reads each file back and ensures the checkout
/// again.
pub(in super::super) async fn check_unpack_and_reuse(
    files: &[NumberedFile],
) -> io::Result<()> {
    let files = [&[(0, Vec::new())][..], files].concat();
    let files = files.as_slice();
    let dir = tempfile::tempdir()?;
    let slug: RepoSlug = "o/r".parse().map_err(io::Error::other)?;
    let at = "a".repeat(40);
    let target =
        RemoteAction::cache_dir(dir.path(), &slug.owner, &slug.name, &at);
    unpack_and_check(files, &target)?;
    let remote = RemoteAction {
        slug,
        at,
        zipballs: None,
        tool_cache: Some(dir.path()),
    };
    assert_eq!(
        remote.ensure_checkout().await.map_err(io::Error::other)?,
        target
    );
    unpack_and_check(files, &target)?;
    let beside = target.parent().map(std::fs::read_dir).transpose()?;
    assert_eq!(beside.map(Iterator::count), Some(1));
    Ok(())
}

/// Unpacks on every thread, where all succeed and leave one intact tree.
pub(in super::super) fn check_concurrent_unpacks(
    files: &[Vec<u8>],
    threads: u8,
) -> io::Result<()> {
    let numbered: Vec<NumberedFile> =
        (0_u8..).zip(files.iter().cloned()).collect();
    let zip = build_numbered_zipball(&numbered);
    let dir = tempfile::tempdir()?;
    let target = dir.path().join("a").join("b");
    let results: Vec<_> = std::thread::scope(|scope| {
        let spawned: Vec<_> = (0..=(threads % 8))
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
    for (name, bytes) in list_expected_entries(&numbered) {
        assert_eq!(std::fs::read(target.join(name))?, bytes);
    }
    let beside = target.parent().map(std::fs::read_dir).transpose()?;
    assert_eq!(beside.map(Iterator::count), Some(1));
    Ok(())
}

/// Checks that unpacked files keep only their permission bits.
pub(in super::super) fn check_keeps_mode_bits(mode: u16) -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let target = dir.path().join("action");
    let file = ("f".to_owned(), vec![1], u32::from(mode) & 0o7777);
    let zip = RepoZipball(bytes::Bytes::from(build_archive("top", &[file])));
    RemoteAction::unpack_zipball(&zip, &target)?;
    let found = std::fs::metadata(target.join("f"))?.permissions().mode();
    assert_eq!(found & 0o7777, u32::from(mode) & 0o777);
    Ok(())
}

/// Checks that unpacking onto a file fails and leaves the file alone.
pub(in super::super) fn check_unpack_onto_file(
    files: &[NumberedFile],
) -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let target = dir.path().join("taken");
    std::fs::write(&target, b"file")?;
    assert!(
        RemoteAction::unpack_zipball(&build_numbered_zipball(files), &target)
            .is_err()
    );
    assert_eq!(std::fs::read(&target)?, b"file");
    Ok(())
}
