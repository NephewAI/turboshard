//! Lists at 100 a page, up to 10 pages, until the list's total is in hand.

use std::future::Future;

use super::error::GitHubError;

/// One page of a list.
pub(super) struct Chunk<T> {
    /// The items worth keeping.
    pub(super) items: Vec<T>,
    /// How many items the page held before any were dropped.
    pub(super) seen: usize,
    /// How many items the whole list holds.
    pub(super) total: usize,
}

impl<T> Chunk<T> {
    /// A page of `seen` items out of `total`, `items` of them kept.
    pub(super) fn new(
        items: Vec<T>,
        seen: usize,
        total: u64,
    ) -> Result<Self, GitHubError> {
        let total =
            usize::try_from(total).map_err(|_| GitHubError::TotalOutOfRange)?;
        Ok(Self { items, seen, total })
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
    pub(super) async fn collect<T, Page>(
        want: Want,
        mut fetch: impl FnMut(u32) -> Page,
    ) -> Result<Vec<T>, GitHubError>
    where
        Page: Future<Output = Result<Chunk<T>, GitHubError>>,
    {
        let mut items = Vec::new();
        let mut seen = 0_usize;
        for page in 1..=Self::MOST {
            let chunk = fetch(page).await?;
            seen = seen.saturating_add(chunk.seen);
            items.extend(chunk.items);
            if chunk.seen == 0 || seen >= chunk.total || want.met(items.len()) {
                return Ok(items);
            }
        }
        tracing::warn!(
            pages = Self::MOST,
            "a list has more pages than are read"
        );
        Ok(items)
    }
}
