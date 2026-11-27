//! Whether the stderr formatter writes colour.

use std::io::{IsTerminal, stderr};

use color_eyre::config::Theme;

use crate::environment::{Host, NoColor};

/// Whether the stderr formatter writes ANSI colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ansi {
    /// Always: GitHub's log renders it.
    Always,
    /// Never: `NO_COLOR` asked for plain text.
    Never,
    /// When stderr is a terminal.
    IfTerminal,
}

impl Ansi {
    /// `NO_COLOR` wins, GitHub renders colour, anywhere else asks the terminal.
    pub(super) const fn of(no_color: NoColor, host: Host) -> Self {
        match (no_color, host) {
            (NoColor::Requested, _) => Self::Never,
            (NoColor::Unset, Host::Github) => Self::Always,
            (NoColor::Unset, Host::Local) => Self::IfTerminal,
        }
    }

    /// The choice settled: a terminal check becomes always or never.
    pub(super) fn settled(self) -> Self {
        match self {
            Self::IfTerminal if !stderr().is_terminal() => Self::Never,
            Self::IfTerminal => Self::Always,
            fixed => fixed,
        }
    }

    /// The color-eyre theme for a settled choice.
    pub(super) fn theme(self) -> Theme {
        match self {
            Self::Always => Theme::dark(),
            Self::Never | Self::IfTerminal => Theme::new(),
        }
    }
}

#[cfg(test)]
mod tests;
