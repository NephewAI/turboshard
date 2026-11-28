//! An archive stays within its limits and keeps no special mode bits.

use crate::tests::support::{Budget, Cases};
use std::os::unix::fs::PermissionsExt;

use bolero::check;

use super::super::Remote;
use super::super::unpack::Limits;
use super::support::zipball;

/// How many cases the property below runs.
static OVER_LIMITS: Budget = Budget::of(Cases::PLENTY);

#[test]
fn an_archive_over_either_limit_fails_and_leaves_nothing_behind() {
    check!().with_type::<(Vec<Vec<u8>>, u16, u8)>().for_each(
        |(files, bytes, entries)| {
            if !OVER_LIMITS.spend() {
                return Ok(());
            }
            let files: Vec<_> =
                files.iter().map(|bytes| (bytes.clone(), 0o644)).collect();
            let total: usize = files.iter().map(|(bytes, _)| bytes.len()).sum();
            let limits = Limits {
                bytes: u64::from(*bytes),
                entries: usize::from(*entries),
            };
            let dir = tempfile::tempdir()?;
            let target = dir.path().join("action");
            let done =
                Remote::unpack_within(&zipball(&files)?, &target, limits);
            let fits = total <= usize::from(*bytes)
                && files.len() <= usize::from(*entries);
            assert_eq!(done.is_ok(), fits);
            assert_eq!(target.exists(), fits);
            assert_eq!(
                std::fs::read_dir(dir.path())?.count(),
                usize::from(fits)
            );
            Ok::<_, std::io::Error>(())
        },
    );
}

#[test]
fn unpacked_files_keep_only_their_permission_bits() {
    check!().with_type::<u16>().for_each(|mode| {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("action");
        Remote::unpack(&zipball(&[(vec![1], u32::from(*mode))])?, &target)?;
        let found = std::fs::metadata(target.join("f0"))?.permissions().mode();
        assert_eq!(found & 0o7777, u32::from(*mode) & 0o777);
        Ok::<_, std::io::Error>(())
    });
}
