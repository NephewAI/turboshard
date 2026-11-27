//! Files in a zipball, unpacked and reused.

use std::io;

use super::zips::{Numbered, Zips};
use crate::actions::api::{GitRef, Owner, RepoName, RepoSlug};
use crate::actions::setups::fetch::Remote;

/// Files in a zipball, unpacked and reused.
pub(in super::super) struct Unpacked;

impl Unpacked {
    /// Unpacks a zipball of `files`, reads each back, and ensures it again.
    pub(in super::super) async fn run(files: &[Numbered]) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let slug = RepoSlug {
            owner: Owner("o".into()),
            name: RepoName("r".into()),
        };
        let at = GitRef("a".repeat(40));
        let target =
            Remote::cache_dir(dir.path(), &slug.owner, &slug.name, &at);
        Remote::unpack(&Zips::of(files)?, &target)?;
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
        Ok(())
    }
}
