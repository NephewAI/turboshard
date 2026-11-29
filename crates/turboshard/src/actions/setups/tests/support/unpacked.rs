//! Files in a zipball, unpacked and reused.

use std::io;
use std::os::unix::fs::PermissionsExt;

use super::zips::{Numbered, Zips};
use crate::actions::api::{GitRef, RepoSlug, Zipball};
use crate::actions::setups::fetch::Remote;

/// Files in a zipball, unpacked and reused.
pub(in super::super) struct Unpacked;

impl Unpacked {
    /// Unpacks a zipball of `files`, reads each back, and ensures it again.
    pub(in super::super) async fn run(files: &[Numbered]) -> io::Result<()> {
        let files = [&[(0, Vec::new())][..], files].concat();
        let files = files.as_slice();
        let dir = tempfile::tempdir()?;
        let slug: RepoSlug = "o/r".parse().map_err(io::Error::other)?;
        let at = GitRef("a".repeat(40));
        let target =
            Remote::cache_dir(dir.path(), &slug.owner, &slug.name, &at);
        Remote::unpack(&Zips::of(files), &target)?;
        for (name, bytes) in Zips::expected(files) {
            assert_eq!(std::fs::read(target.join(&name))?, bytes);
        }
        let remote = Remote {
            slug,
            at,
            github: None,
            tool_cache: Some(dir.path()),
        };
        assert_eq!(remote.ensure().await.map_err(io::Error::other)?, target);
        Remote::unpack(&Zips::of(files), &target)?;
        for (name, bytes) in Zips::expected(files) {
            assert_eq!(std::fs::read(target.join(&name))?, bytes);
        }
        let beside = target.parent().map(std::fs::read_dir).transpose()?;
        assert_eq!(beside.map(Iterator::count), Some(1));
        Ok(())
    }

    /// Unpacks on every thread; all succeed and leave one intact tree.
    pub(in super::super) fn race(
        files: &[Vec<u8>],
        threads: u8,
    ) -> io::Result<()> {
        let numbered: Vec<Numbered> =
            (0_u8..).zip(files.iter().cloned()).collect();
        let zip = Zips::of(&numbered);
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("a").join("b");
        let results: Vec<_> = std::thread::scope(|scope| {
            let spawned: Vec<_> = (0..=(threads % 8))
                .map(|_| scope.spawn(|| Remote::unpack(&zip, &target)))
                .collect();
            spawned
                .into_iter()
                .map(std::thread::ScopedJoinHandle::join)
                .collect()
        });
        assert!(results.iter().all(|done| matches!(done, Ok(Ok(())))));
        for (name, bytes) in Zips::expected(&numbered) {
            assert_eq!(std::fs::read(target.join(name))?, bytes);
        }
        let beside = target.parent().map(std::fs::read_dir).transpose()?;
        assert_eq!(beside.map(Iterator::count), Some(1));
        Ok(())
    }

    /// Unpacked files keep only their permission bits.
    pub(in super::super) fn mode(mode: u16) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("action");
        let file = ("f".to_owned(), vec![1], u32::from(mode) & 0o7777);
        let zip = Zipball(bytes::Bytes::from(Zips::archive("top", &[file])));
        Remote::unpack(&zip, &target)?;
        let found = std::fs::metadata(target.join("f"))?.permissions().mode();
        assert_eq!(found & 0o7777, u32::from(mode) & 0o777);
        Ok(())
    }

    /// Unpacking onto a file fails and leaves the file alone.
    pub(in super::super) fn onto_a_file(files: &[Numbered]) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("taken");
        std::fs::write(&target, b"file")?;
        assert!(Remote::unpack(&Zips::of(files), &target).is_err());
        assert_eq!(std::fs::read(&target)?, b"file");
        Ok(())
    }
}
