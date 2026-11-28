//! Whether turbo checks the package manager.

/// Whether turbo insists on a recognised package manager and its lockfile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PackageManagerCheck {
    /// As `turbo run` does.
    #[default]
    Required,
    /// `--dangerously-disable-package-manager-check`, for the parity corpus.
    Skipped,
}
