use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::failure::Failure;
use super::place::Place;

/// An edit to one package's files.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(in crate::turbo) struct Edit {
    /// Which package, modulo the package count.
    package: u8,
    /// Where in it.
    place: Place,
}

impl Edit {
    /// The package the edit lands in, among `count`.
    pub(in crate::turbo) fn package(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }

    /// Where the edit lands.
    pub(in crate::turbo) const fn place(self) -> Place {
        self.place
    }

    /// Applies the edit to the files under `root`, without committing it.
    pub(in crate::turbo) fn apply(
        self,
        root: &Path,
        packages: usize,
    ) -> Result<(), Failure> {
        let at = self.package(packages);
        let package = root.join("packages").join(format!("p{at}"));
        let file = match self.place {
            Place::Input => package.join("src").join("index.txt"),
            Place::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file)?;
        text.push_str("edited\n");
        fs::write(file, text)?;
        Ok(())
    }
}
