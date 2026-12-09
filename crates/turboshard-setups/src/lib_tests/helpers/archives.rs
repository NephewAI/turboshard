//! The archives that tests serve as remote actions and unpack.

use futures::future::BoxFuture;
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{DownloadError, RepoSlug, RepoZipball, ZipballSource};

/// An archive that counts how often it was fetched.
#[derive(Debug)]
struct HeldArchive {
    /// The key of the archive, written `owner/repo/ref`.
    key: String,
    /// The bytes of the zip file.
    body: bytes::Bytes,
    /// The number of fetches so far.
    fetched: AtomicUsize,
}

/// Archives by `owner/repo/ref`.
#[derive(Debug, Default)]
pub(crate) struct ServedArchives(Vec<HeldArchive>);

impl ServedArchives {
    /// Returns this source with one more archive.
    pub(crate) fn with_zipball(
        mut self,
        repo: &str,
        sha: &str,
        body: bytes::Bytes,
    ) -> Self {
        self.0.push(HeldArchive {
            key: format!("{repo}/{sha}"),
            body,
            fetched: AtomicUsize::new(0),
        });
        self
    }

    /// Finds the archive held under a key.
    fn find_held_archive(&self, key: &str) -> Option<&HeldArchive> {
        self.0.iter().find(|held| held.key == key)
    }

    /// Returns how often an archive was fetched.
    pub(crate) fn fetch_count(&self, repo: &str, sha: &str) -> usize {
        let held = self.find_held_archive(&format!("{repo}/{sha}"));
        held.map_or(0, |held| held.fetched.load(Ordering::Relaxed))
    }
}

impl ZipballSource for ServedArchives {
    fn fetch_zipball<'a>(
        &'a self,
        repo: &'a RepoSlug,
        at: &'a str,
    ) -> BoxFuture<'a, Result<RepoZipball, DownloadError>> {
        let held = self.find_held_archive(&format!("{repo}/{at}"));
        let body = held.map(|held| {
            held.fetched.fetch_add(1, Ordering::Relaxed);
            RepoZipball(held.body.clone())
        });
        let missing = || DownloadError(String::from("404"));
        Box::pin(async move { body.ok_or_else(missing) })
    }
}

/// A file of a repository: its path, its bytes and its Unix mode.
pub(crate) type ModedFile<'a> = (&'a str, &'a [u8], u32);

/// Builds the archive of `files` under the top directory `root`, with
/// directories too.
pub(crate) fn build_archive(root: &str, files: &[ModedFile]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default();
    writer.add_directory(format!("{root}/"), plain).ok();
    for (path, bytes, mode) in files {
        for (end, _) in path.rmatch_indices('/') {
            let dir = path.get(..end).unwrap_or_default();
            writer.add_directory(format!("{root}/{dir}/"), plain).ok();
        }
        let options = plain.external_attributes(mode << 16);
        writer.start_file(format!("{root}/{path}"), options).ok();
        writer.write_all(bytes).ok();
    }
    writer
        .finish()
        .map(io::Cursor::into_inner)
        .unwrap_or_default()
}

/// Builds the archive of a repository that holds these files, all of mode
/// 0o644.
pub(crate) fn build_zipball(files: &[(&str, &str)]) -> RepoZipball {
    let moded: Vec<ModedFile> = files
        .iter()
        .map(|(path, text)| (*path, text.as_bytes(), 0o644))
        .collect();
    RepoZipball(bytes::Bytes::from(build_archive("o-r-abc", &moded)))
}
