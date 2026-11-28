//! A case's slice of the shared server: the repositories of one owner.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::actions::api::{RepoSlug, SlugError};

/// How many cases have opened, which names the next owner.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A case's slice of the shared server: the repositories of one owner.
pub(in crate::actions::api) struct Case {
    /// The owner every path of the case names.
    pub(super) owner: String,
    /// Its repository, `owner/r`.
    slug: RepoSlug,
    /// The routes it has added to the server.
    pub(super) routes: Mutex<Vec<usize>>,
}

impl Case {
    /// A case with an owner no other case uses.
    pub(in crate::actions::api) fn open() -> Result<Self, SlugError> {
        Self::named("case")
    }

    /// A case whose owner starts with `name`, and which no other case shares.
    pub(in crate::actions::api) fn named(
        name: &str,
    ) -> Result<Self, SlugError> {
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        let owner = format!("{name}-{number}");
        Ok(Self {
            slug: format!("{owner}/r").parse()?,
            owner,
            routes: Mutex::new(Vec::new()),
        })
    }

    /// The case's repository, `owner/r`.
    pub(in crate::actions::api) fn slug(&self) -> RepoSlug {
        self.slug.clone()
    }

    /// The path of the case's repository, then `tail`.
    pub(in crate::actions::api) fn repo(&self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner)
    }

    /// The path of the case's organization, then `tail`.
    pub(in crate::actions::api) fn org(&self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner)
    }

    /// A path of the case that is neither a repository's nor an organization's.
    pub(in crate::actions::api) fn other(&self, tail: &str) -> String {
        format!("/{}{tail}", self.owner)
    }
}
