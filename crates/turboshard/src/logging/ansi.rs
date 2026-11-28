//! Whether the stderr formatter writes colour.

use std::io::{IsTerminal, stderr};

use bolero_generator::TypeGenerator;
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

/// Whether stderr is a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Terminal {
    /// Stderr is a terminal.
    Attached,
    /// Stderr is a file or a pipe.
    Detached,
}

impl From<bool> for Terminal {
    fn from(is_terminal: bool) -> Self {
        if is_terminal {
            Self::Attached
        } else {
            Self::Detached
        }
    }
}

impl Terminal {
    /// Whether this process's stderr is a terminal.
    pub(super) fn of_stderr() -> Self {
        Self::from(stderr().is_terminal())
    }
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
    pub(super) const fn settled(self, terminal: Terminal) -> Self {
        match (self, terminal) {
            (Self::IfTerminal, Terminal::Detached) => Self::Never,
            (Self::IfTerminal, Terminal::Attached) => Self::Always,
            (fixed, _) => fixed,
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
