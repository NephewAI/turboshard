//! Lists at 100 a page, up to 10 pages, until the list's total is in hand.

use std::collections::BTreeSet;
use std::future::Future;

use http::Method;

use super::limit::Limit;
use super::{GitHub, GitHubError};

/// One page of a list.
pub(super) struct Chunk<T> {
    /// The page's items.
    pub(super) items: Vec<T>,
    /// How many items the whole list holds.
    pub(super) total: usize,
}

impl<T> Chunk<T> {
    /// A page of `items` out of `total`.
    pub(super) fn new(items: Vec<T>, total: u64) -> Result<Self, GitHubError> {
        let total =
            usize::try_from(total).map_err(|_| GitHubError::TotalOutOfRange)?;
        Ok(Self { items, total })
    }
}

/// How much of a list a caller needs.
#[derive(Clone, Copy)]
pub(super) enum Want {
    /// Every item, up to the page limit.
    All,
    /// Stop once this many items are in hand.
    AtLeast(usize),
}

impl Want {
    /// Whether `held` items are enough.
    fn met(self, held: usize) -> bool {
        match self {
            Self::All => false,
            Self::AtLeast(count) => held >= count,
        }
    }
}

/// Collects a list page by page.
pub(super) struct Pages;

impl Pages {
    /// The page size every list asks for.
    pub(super) const PER_PAGE: u32 = 100;

    /// The most pages one list is read for.
    const MOST: u32 = 10;

    /// Fetches pages from 1 until the total, an empty page or `want`.
    pub(super) async fn collect<T, K: Ord, Page>(
        want: Want,
        mut fetch: impl FnMut(u32) -> Page,
        key: impl Fn(&T) -> K,
        keep: impl Fn(&T) -> bool,
    ) -> Result<Vec<T>, GitHubError>
    where
        Page: Future<Output = Result<Chunk<T>, GitHubError>>,
    {
        // An item listed twice counts once, and the total is the latest page's.
        let mut kept = Vec::new();
        let mut listed = BTreeSet::new();
        for page in 1..=Self::MOST {
            let chunk = fetch(page).await?;
            let empty = chunk.items.is_empty();
            for item in chunk.items {
                if listed.insert(key(&item)) && keep(&item) {
                    kept.push(item);
                }
            }
            if empty || listed.len() >= chunk.total || want.met(kept.len()) {
                return Ok(kept);
            }
        }
        tracing::warn!(
            pages = Self::MOST,
            "a list has more pages than are read"
        );
        Ok(kept)
    }
}

impl GitHub {
    /// One page of a list, decoded as `T`.
    pub(super) async fn page<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        page: u32,
    ) -> Result<T, GitHubError> {
        let joined = if path.contains('?') { '&' } else { '?' };
        let per = Pages::PER_PAGE;
        let path = format!("{path}{joined}per_page={per}&page={page}");
        let body = self.fetch(Method::GET, &path, Limit::Api).await?;
        Ok(serde_json::from_slice(&body)?)
    }
}
