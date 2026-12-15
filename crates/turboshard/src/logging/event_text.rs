//! The bytes of one log event, checked for lines the runner could read as
//! workflow commands.

/// # Event Text
///
/// The bytes of one log event. The runner ends a line at `\r` or `\n`.
#[derive(Debug, Clone, Copy)]
pub(super) struct EventText<'a>(pub(super) &'a [u8]);

impl EventText<'_> {
    /// Tells whether a line starts, after leading whitespace, with `::` or
    /// `##[`, the two forms the runner reads as a command.
    pub(super) fn can_start_command(self) -> bool {
        String::from_utf8_lossy(self.0)
            .split(['\r', '\n'])
            .map(str::trim_start)
            .any(|line| line.starts_with("::") || line.starts_with("##["))
    }
}
