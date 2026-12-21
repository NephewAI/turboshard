//! The runner's tool cache, whose paths are recorded as the hosted runners'.

/// The components of the tool cache that GitHub-hosted runners use.
const HOSTED_TOOL_CACHE: [&str; 2] = ["opt", "hostedtoolcache"];

/// # Tool Cache
///
/// The components of the runner's tool cache when it is not the hosted one;
/// empty when there is no rewriting to do.
#[derive(Debug, Clone, Default)]
pub(super) struct ToolCache(Vec<String>);

impl ToolCache {
    /// The tool cache whose components are `parts`; the hosted directory itself
    /// needs no rewriting.
    pub(super) fn at_components(parts: &[&str]) -> Self {
        Self(
            Some(parts)
                .filter(|parts| **parts != HOSTED_TOOL_CACHE)
                .into_iter()
                .flatten()
                .map(|part| (*part).to_owned())
                .collect(),
        )
    }

    /// Renders the path with components `parts`, moved under the hosted tool
    /// cache when it lies under this one.
    pub(super) fn render_path(&self, parts: &[&str]) -> String {
        let below = parts
            .get(self.0.len()..)
            .filter(|_| !self.0.is_empty())
            .filter(|_| {
                parts
                    .iter()
                    .zip(&self.0)
                    .all(|(part, cache)| *part == cache)
            });
        let moved = below.map(|below| {
            HOSTED_TOOL_CACHE.iter().chain(below).copied().collect()
        });
        format!("/{}", moved.unwrap_or_else(|| parts.to_vec()).join("/"))
    }
}
