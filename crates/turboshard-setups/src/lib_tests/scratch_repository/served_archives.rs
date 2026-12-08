//! This module holds archives in memory and serves them the way a GitHub client
//! does.

use std::sync::atomic::{AtomicUsize, Ordering};

use bytes::Bytes;
use futures::future::BoxFuture;

use crate::{DownloadError, RepoSlug, RepoZipball, ZipballSource};

/// An archive that counts how often it was fetched.
#[derive(Debug)]
struct HeldArchive {
    /// The key of the archive, written `owner/repo/ref`.
    key: String,
    /// The bytes of the zip file.
    body: Vec<u8>,
    /// The number of fetches so far.
    fetched: AtomicUsize,
}

/// Archives by `owner/repo/ref`.
#[derive(Debug, Default)]
pub(in super::super) struct ServedArchives(Vec<HeldArchive>);

impl ServedArchives {
    /// Returns this source with one more archive.
    pub(in super::super) fn with_zipball(
        mut self,
        repo: &str,
        sha: &str,
        body: Vec<u8>,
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
    pub(in super::super) fn fetch_count(&self, repo: &str, sha: &str) -> usize {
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
            RepoZipball(Bytes::from(held.body.clone()))
        });
        let missing = || DownloadError(String::from("404"));
        Box::pin(async move { body.ok_or_else(missing) })
    }
}
