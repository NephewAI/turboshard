//! An edit to one fixture package and where it lands.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::place_kind::PlaceKind;
use crate::lib_tests::helpers::test_failure::TestFailure;

/// An edit to one package's files.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct WorkspaceEdit {
    /// Which package, taken modulo the package count.
    package: u8,
    /// Where in the package the edit lands.
    pub(crate) place: PlaceKind,
}

impl WorkspaceEdit {
    /// Returns the index of the package that the edit lands in, among `count`
    /// packages.
    pub(crate) fn package_index(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }

    /// Applies the edit to the files under `root` without committing it.
    pub(crate) fn apply_to_root(
        self,
        root: &Path,
        packages: usize,
    ) -> Result<(), TestFailure> {
        let at = self.package_index(packages);
        let package = root.join("packages").join(format!("p{at}"));
        let file = match self.place {
            PlaceKind::Input => package.join("src").join("index.txt"),
            PlaceKind::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file)?;
        text.push_str("edited\n");
        fs::write(file, text)?;
        Ok(())
    }
}
