//! One entry of git's index as `git ls-files -s -z` writes it.

use crate::trace::blob::BlobId;
use crate::trace::paths::RepoPath;

/// The mode git gives a submodule entry, which holds no blob.
const SUBMODULE_MODE: &str = "160000";

/// One line of `git ls-files -s -z`: a tracked file and its blob id.
pub(super) struct IndexEntry {
    /// The tracked path.
    pub(super) path: RepoPath,
    /// The blob id of the file at the index.
    pub(super) blob: BlobId,
}

impl IndexEntry {
    /// Reads an entry of stage 0 that is no submodule.
    pub(super) fn parse_entry(entry: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(entry).ok()?;
        let (meta, path) = text.split_once('\t')?;
        let mut fields = meta.split(' ');
        let (mode, sha, stage) =
            (fields.next()?, fields.next()?, fields.next()?);
        let plain =
            stage.parse::<u8>().ok() == Some(0) && mode != SUBMODULE_MODE;
        let blob = BlobId::from_hex(sha).filter(|_| plain)?;
        Some(Self {
            path: RepoPath(path.to_owned()),
            blob,
        })
    }

    /// Gives the path of an entry, whatever its stage or mode.
    pub(super) fn name_entry(entry: &[u8]) -> Option<RepoPath> {
        let tab = entry.iter().position(|byte| *byte == b'\t')?;
        let path = entry.get(tab.saturating_add(1)..)?;
        Some(RepoPath(String::from_utf8_lossy(path).into_owned()))
    }
}
