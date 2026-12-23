//! The pnpm links that a task looked through, found from the paths it touched
//! below `node_modules`.

use bolero_generator::TypeGenerator;

use super::paths::PathClass;
use super::resolution::{MODULES_DIRECTORY, PNPM_STORE, PackageResolution};

/// The name that stands for every link of a directory, or of a scope.
pub(super) const EVERY_NAME: &str = "*";

/// The directory of links that holds a launcher for each program of what is
/// declared there. As a name, it stands for all of them.
pub(super) const PROGRAMS: &str = ".bin";

/// The `node_modules` directory a link was looked for in.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(crate) enum LookupBase {
    /// The one of this repository-relative directory, empty for the root.
    Importer(String),
    /// The one beside the package in this directory of the store.
    Store(String),
    /// The one pnpm hoists packages into, inside the store.
    Hoisted,
}

/// A base and the components that follow its directory of links.
type BasedPath<'a, 'b> = (LookupBase, &'a [&'b str]);

/// A link a task looked for: where, and under which name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(crate) struct LinkLookup {
    /// The directory of links.
    pub(crate) base: LookupBase,
    /// The package's name, `*` for all, `@scope/*` for a whole scope, or `.bin`
    /// for the programs.
    pub(crate) name: String,
}

impl LinkLookup {
    /// Reads the lookup from the components of a path below the first
    /// `node_modules`, whose own directory is `directory`.
    pub(super) fn read_below_modules(
        directory: &[&str],
        below: &[&str],
    ) -> Option<Self> {
        let (base, rest) = match below.split_first() {
            Some((&first, rest)) if first == PNPM_STORE => {
                Self::read_store(rest)?
            }
            _ => (LookupBase::Importer(directory.join("/")), below),
        };
        Some(Self {
            base,
            name: Self::read_name(rest)?,
        })
    }

    /// Reads the base inside the store, where `rest` follows `.pnpm`.
    fn read_store<'a, 'b>(rest: &'a [&'b str]) -> Option<BasedPath<'a, 'b>> {
        match rest {
            [] => Some((LookupBase::Hoisted, rest)),
            [modules, links @ ..] if *modules == MODULES_DIRECTORY => {
                Some((LookupBase::Hoisted, links))
            }
            [id, modules, links @ ..] if *modules == MODULES_DIRECTORY => {
                Some((LookupBase::Store((*id).to_owned()), links))
            }
            _ => None,
        }
    }

    /// Reads the name a path below a directory of links asks for; none for
    /// the tools' own dot entries but the programs.
    fn read_name(rest: &[&str]) -> Option<String> {
        match rest {
            [] => Some(EVERY_NAME.to_owned()),
            [first, ..] if first.starts_with('.') => {
                (*first == PROGRAMS).then(|| PROGRAMS.to_owned())
            }
            [scope] if scope.starts_with('@') => {
                Some(format!("{scope}/{EVERY_NAME}"))
            }
            [scope, name, ..] if scope.starts_with('@') => {
                Some(format!("{scope}/{name}"))
            }
            [name, ..] => Some((*name).to_owned()),
        }
    }

    /// Whether the lookup stands for more than one name.
    pub(super) fn is_every_name(&self) -> bool {
        self.name.ends_with(EVERY_NAME)
    }

    /// The repository-relative path of the link, or of the directory of links
    /// for every name.
    pub(super) fn to_link_path(&self) -> String {
        let base = match &self.base {
            LookupBase::Importer(directory) => directory.clone(),
            LookupBase::Store(id) => {
                format!("{MODULES_DIRECTORY}/{PNPM_STORE}/{id}")
            }
            LookupBase::Hoisted => {
                format!("{MODULES_DIRECTORY}/{PNPM_STORE}")
            }
        };
        let name = self.name.trim_end_matches(EVERY_NAME);
        [base.as_str(), MODULES_DIRECTORY, name]
            .iter()
            .filter(|part| !part.is_empty())
            .map(|part| part.trim_end_matches('/'))
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// Sorts the path below the `node_modules` that ends `above`.
pub(super) fn classify_modules(above: &[&str], below: &[&str]) -> PathClass {
    if let Some(package) = PackageResolution::read_below_modules(below) {
        return PathClass::Resolution(package);
    }
    let directory = above.split_last().map_or(above, |(_, rest)| rest);
    LinkLookup::read_below_modules(directory, below)
        .map_or(PathClass::Dropped, PathClass::Link)
}

#[cfg(test)]
mod lookup_tests;
