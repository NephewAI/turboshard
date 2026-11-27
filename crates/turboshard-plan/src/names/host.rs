//! The built-in host capabilities.

use super::CapName;

/// The capabilities every config has, as host capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuiltinHost {
    /// Linux runners.
    Linux,
    /// macOS runners.
    Macos,
    /// Windows runners.
    Windows,
    /// x86-64 runners.
    X64,
    /// arm64 runners.
    Arm64,
}

impl BuiltinHost {
    /// Every built-in host, in a fixed order.
    pub const ALL: [Self; 5] = [
        Self::Linux,
        Self::Macos,
        Self::Windows,
        Self::X64,
        Self::Arm64,
    ];

    /// The capability name the config writes.
    #[must_use]
    pub fn name(self) -> CapName {
        CapName::from(match self {
            Self::Linux => "linux",
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::X64 => "x64",
            Self::Arm64 => "arm64",
        })
    }
}
