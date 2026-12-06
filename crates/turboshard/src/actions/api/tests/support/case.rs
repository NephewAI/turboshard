//! A case's slice of the shared server: the repositories of one owner.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::actions::api::{RepoSlug, SlugError};

/// How many cases have opened, which names the next owner.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A case's slice of the shared server: the repositories of one owner.
pub(crate) struct ApiCase {
    /// The owner every path of the case names.
    pub(super) owner: String,
    /// Its repository, `owner/r`.
    slug: RepoSlug,
    /// The routes it has added to the server.
    pub(super) routes: Mutex<Vec<usize>>,
}

impl ApiCase {
    /// A case with an owner no other case uses.
    pub(crate) fn open_case() -> Result<Self, SlugError> {
        Self::open_named("case")
    }

    /// A case whose owner starts with `name`, and which no other case shares.
    pub(crate) fn open_named(name: &str) -> Result<Self, SlugError> {
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        let owner = format!("{name}-{number}");
        Ok(Self {
            slug: format!("{owner}/r").parse()?,
            owner,
            routes: Mutex::new(Vec::new()),
        })
    }

    /// The case's repository, `owner/r`.
    pub(crate) fn repo_slug(&self) -> RepoSlug {
        self.slug.clone()
    }

    /// The path of the case's repository, then `tail`.
    pub(crate) fn repo_path(&self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner)
    }

    /// The path of the case's organization, then `tail`.
    pub(crate) fn org_path(&self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner)
    }

    /// A path of the case that is neither a repository's nor an organization's.
    pub(crate) fn other_path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.owner)
    }
}
