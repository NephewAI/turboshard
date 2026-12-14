//! The paging of GitHub list requests, at up to 100 items a page for up to 10
//! pages, until the list's total is in hand.

use std::collections::BTreeSet;
use std::future::Future;

use octocrab::Page;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{GitHubClient, GitHubError};

/// One page of a list, with the size of the whole list.
pub(super) struct PageChunk<T> {
    /// The items on this page.
    pub(super) items: Vec<T>,
    /// How many items the whole list holds, which is `usize::MAX` when GitHub
    /// omits the total.
    pub(super) total: usize,
}

impl<T> PageChunk<T> {
    /// Builds a page of `items` out of a list of `total` items.
    pub(super) fn new(items: Vec<T>, total: Option<u64>) -> Self {
        let total = total.map(usize::try_from).and_then(Result::ok);
        Self {
            items,
            total: total.unwrap_or(usize::MAX),
        }
    }
}

impl<T> From<Page<T>> for PageChunk<T> {
    fn from(mut page: Page<T>) -> Self {
        Self::new(page.take_items(), page.total_count)
    }
}

/// The paging parameters of a list request.
#[derive(Serialize)]
pub(super) struct PageQuery {
    /// How many items a page holds.
    per_page: u8,
    /// The page number, counted from 1.
    page: u32,
}

impl From<u32> for PageQuery {
    /// Builds the query for page `page` at the full page size.
    fn from(page: u32) -> Self {
        Self::with_size(PAGE_SIZE, page)
    }
}

impl PageQuery {
    /// Builds the query for page `page` of `per_page` items, at most the full
    /// page size.
    pub(super) fn with_size(per_page: u8, page: u32) -> Self {
        Self {
            per_page: per_page.min(PAGE_SIZE),
            page,
        }
    }
}

/// The page size that a list asks for unless it needs fewer items, in items.
pub(super) const PAGE_SIZE: u8 = 100;

/// The most pages that one list is read for.
const MOST_PAGES: u32 = 10;

/// Fetches pages from page 1 until the list's total, an empty page or `want`
/// kept items is reached. An item listed twice counts once.
pub(super) async fn collect_pages<T, K: Ord, Page>(
    want: Option<usize>,
    mut fetch: impl FnMut(u32) -> Page,
    key: impl Fn(&T) -> K,
    keep: impl Fn(&T) -> bool,
) -> Result<Vec<T>, GitHubError>
where
    Page: Future<Output = Result<PageChunk<T>, GitHubError>>,
{
    // An item listed twice counts once, and the total is the latest page's.
    let mut kept = Vec::new();
    let mut listed = BTreeSet::new();
    for page in 1..=MOST_PAGES {
        let chunk = fetch(page).await?;
        let empty = chunk.items.is_empty();
        for item in chunk.items {
            if listed.insert(key(&item)) && keep(&item) {
                kept.push(item);
            }
        }
        if empty
            || listed.len() >= chunk.total
            || want.is_some_and(|count| kept.len() >= count)
        {
            return Ok(kept);
        }
    }
    tracing::warn!(pages = MOST_PAGES, "a list has more pages than are read");
    Ok(kept)
}

impl GitHubClient {
    /// Fetches one page of the list at `path`, asked with `query`.
    pub(super) async fn get_chunk<T: DeserializeOwned>(
        &self,
        path: &str,
        query: impl Serialize + Send,
    ) -> Result<PageChunk<T>, GitHubError> {
        let list: Page<T> = self.octo.get(path, Some(&query)).await?;
        Ok(PageChunk::from(list))
    }
}
