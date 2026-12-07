//! Output split at its stopped blocks.

/// Output that is split into the lines inside stopped blocks and the lines
/// outside them.
#[derive(Debug, Default)]
pub(crate) struct StoppedBlocks<'a> {
    /// The lines outside any `stop-commands` block, without the markers.
    pub(crate) outside: Vec<&'a str>,
    /// The lines inside a block, without the markers.
    pub(crate) inside: Vec<&'a str>,
    /// The token of the block that is still open, or `None` when every block is
    /// closed.
    pub(crate) open: Option<&'a str>,
}

impl<'a> StoppedBlocks<'a> {
    /// Splits text at its `::stop-commands::TOKEN` and `::TOKEN::` marker
    /// lines.
    pub(crate) fn split_stop_blocks(text: &'a str) -> Self {
        text.lines().fold(Self::default(), |mut split, line| {
            let named = line.strip_prefix("::");
            let closes = split.open.is_some_and(|token| {
                named.and_then(|name| name.strip_suffix("::")) == Some(token)
            });
            match (split.open, line.strip_prefix("::stop-commands::")) {
                (None, Some(token)) => split.open = Some(token),
                (Some(_), _) if closes => split.open = None,
                (Some(_), _) => split.inside.push(line),
                (None, None) => split.outside.push(line),
            }
            split
        })
    }
}

impl<'a> StoppedBlocks<'a> {
    /// Joins lines into text, each ending in a newline.
    pub(crate) fn join_lines(lines: &[&str]) -> String {
        lines.iter().flat_map(|line| [*line, "\n"]).collect()
    }

    /// Returns the lines outside any stopped block as text, each ending in a
    /// newline.
    pub(crate) fn collect_outside_text(text: &'a str) -> String {
        Self::join_lines(&Self::split_stop_blocks(text).outside)
    }
}
