//! Output split at its stopped blocks.

/// Output split into what is inside stopped blocks and what is outside.
#[derive(Debug, Default)]
pub(crate) struct StoppedBlocks<'a> {
    /// Lines outside any `stop-commands` block, markers excluded.
    pub(crate) outside: Vec<&'a str>,
    /// Lines inside a block, markers excluded.
    pub(crate) inside: Vec<&'a str>,
    /// The token of the block still open, if any.
    pub(crate) open: Option<&'a str>,
}

impl<'a> StoppedBlocks<'a> {
    /// Splits text at its `::stop-commands::TOKEN` and `::TOKEN::` lines.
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
    /// Lines as text, each ending in a newline.
    pub(crate) fn join_lines(lines: &[&str]) -> String {
        lines.iter().flat_map(|line| [*line, "\n"]).collect()
    }

    /// The lines outside any stopped block, each ending in a newline.
    pub(crate) fn collect_outside_text(text: &'a str) -> String {
        Self::join_lines(&Self::split_stop_blocks(text).outside)
    }
}
