//! Files in a zipball, unpacked and reused.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::zips::{NumberedFile, ZipArchives};
use crate::fetch::RemoteAction;
use crate::{RepoSlug, RepoZipball};

/// Files in a zipball, unpacked and reused.
pub(in super::super) struct UnpackedFiles;

/// Unpacks `files` into `target` and reads each entry back.
fn unpack_and_check(files: &[NumberedFile], target: &Path) -> io::Result<()> {
    RemoteAction::unpack_zipball(&ZipArchives::from_numbered(files), target)?;
    ZipArchives::to_expected_entries(files)
        .into_iter()
        .try_for_each(|(name, bytes)| {
            assert_eq!(std::fs::read(target.join(&name))?, bytes);
            Ok::<(), io::Error>(())
        })
}

impl UnpackedFiles {
    /// Unpacks a zipball of `files`, reads each back, and ensures it again.
    pub(in super::super) async fn run_case(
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

    /// Unpacks on every thread; all succeed and leave one intact tree.
    pub(in super::super) fn unpack_on_every_thread(
        files: &[Vec<u8>],
        threads: u8,
    ) -> io::Result<()> {
        let numbered: Vec<NumberedFile> =
            (0_u8..).zip(files.iter().cloned()).collect();
        let zip = ZipArchives::from_numbered(&numbered);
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
        for (name, bytes) in ZipArchives::to_expected_entries(&numbered) {
            assert_eq!(std::fs::read(target.join(name))?, bytes);
        }
        let beside = target.parent().map(std::fs::read_dir).transpose()?;
        assert_eq!(beside.map(Iterator::count), Some(1));
        Ok(())
    }

    /// Unpacked files keep only their permission bits.
    pub(in super::super) fn check_keeps_mode_bits(mode: u16) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("action");
        let file = ("f".to_owned(), vec![1], u32::from(mode) & 0o7777);
        let zip = RepoZipball(bytes::Bytes::from(ZipArchives::build_archive(
            "top",
            &[file],
        )));
        RemoteAction::unpack_zipball(&zip, &target)?;
        let found = std::fs::metadata(target.join("f"))?.permissions().mode();
        assert_eq!(found & 0o7777, u32::from(mode) & 0o777);
        Ok(())
    }

    /// Unpacking onto a file fails and leaves the file alone.
    pub(in super::super) fn onto_a_file(
        files: &[NumberedFile],
    ) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("taken");
        std::fs::write(&target, b"file")?;
        assert!(
            RemoteAction::unpack_zipball(
                &ZipArchives::from_numbered(files),
                &target
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&target)?, b"file");
        Ok(())
    }
}
