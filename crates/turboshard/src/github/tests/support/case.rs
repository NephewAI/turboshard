//! A case's slice of the shared server: the repositories of one owner.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use turboshard_setups::{RepoSlug, SlugError};

/// How many cases have opened, which names the owner of the next case.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A case's slice of the shared server, which holds the repositories of one
/// owner.
pub(crate) struct ApiCase {
    /// The owner that every path of the case names.
    pub(super) owner: String,
    /// The case's repository, as `owner/r`.
    slug: RepoSlug,
    /// The routes that the case has added to the server.
    pub(super) routes: Mutex<Vec<usize>>,
}

impl ApiCase {
    /// Opens a case with an owner that no other case uses.
    pub(crate) fn open_case() -> Result<Self, SlugError> {
        Self::open_named("case")
    }

    /// Opens a case whose owner starts with `name` and which no other case
    /// shares.
    pub(crate) fn open_named(name: &str) -> Result<Self, SlugError> {
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        let owner = format!("{name}-{number}");
        Ok(Self {
            slug: format!("{owner}/r").parse()?,
            owner,
            routes: Mutex::new(Vec::new()),
        })
    }

    /// Returns the case's repository, as `owner/r`.
    pub(crate) fn repo_slug(&self) -> RepoSlug {
        self.slug.clone()
    }

    /// Returns the path of the case's repository followed by `tail`.
    pub(crate) fn repo_path(&self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner)
    }

    /// Returns the path of the case's organization followed by `tail`.
    pub(crate) fn org_path(&self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner)
    }

    /// Returns a path of the case that is neither a repository's nor an
    /// organization's.
    pub(crate) fn other_path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.owner)
    }
}
