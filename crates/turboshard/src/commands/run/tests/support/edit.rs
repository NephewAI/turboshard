//! An edit to one package's files.

use bolero_generator::TypeGenerator;

use super::Place;

/// An edit to one package's files.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct Edit {
    /// Which package, modulo the package count.
    package: u8,
    /// Where in it.
    pub(crate) place: Place,
}

impl Edit {
    /// The package the edit lands in, among `count`.
    pub(crate) fn package(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }
}
