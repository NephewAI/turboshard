//! Input keys: the globs one task lists as its inputs.

use std::iter::once;

use bolero_generator::TypeGenerator;

use crate::pattern::GlobPattern;

/// The inputs of one task: up to two includes, then a `!`-negation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct InputKey {
    /// The first include.
    pub first: GlobPattern,
    /// The second include, when there is one.
    pub second: Option<GlobPattern>,
    /// The negated glob, when there is one.
    pub negated: Option<GlobPattern>,
}

impl InputKey {
    /// A key of one include.
    #[must_use]
    pub fn from_include(pattern: GlobPattern) -> Self {
        Self {
            first: pattern,
            second: None,
            negated: None,
        }
    }

    /// A key of one include and one negation.
    #[must_use]
    pub fn with_negation(include: GlobPattern, negated: GlobPattern) -> Self {
        Self {
            negated: Some(negated),
            ..Self::from_include(include)
        }
    }

    /// The globs as turbo.json lists them, negations last.
    #[must_use]
    pub fn as_globs(self) -> Vec<String> {
        let includes = once(self.first).chain(self.second);
        let negation = self
            .negated
            .map(|negated| format!("!{}", negated.as_glob()));
        includes
            .map(|include| include.as_glob().to_owned())
            .chain(negation)
            .collect()
    }

    /// Whether a glob in the key walks from a file, which the disk answers.
    #[must_use]
    pub fn walks_below_a_file(self) -> bool {
        once(self.first)
            .chain(self.second)
            .chain(self.negated)
            .any(GlobPattern::walks_from_a_file)
    }

    /// Every pattern alone, and the two broadest ones minus every pattern.
    #[must_use]
    pub fn build_battery() -> Vec<Self> {
        let alone = GlobPattern::ALL.iter().chain(GlobPattern::FILE_ROOTS);
        let broad = [GlobPattern::Everything, GlobPattern::EveryTs];
        let minus = GlobPattern::ALL.iter().flat_map(|negated| {
            broad.map(|include| Self::with_negation(include, *negated))
        });
        alone
            .map(|pattern| Self::from_include(*pattern))
            .chain(minus)
            .collect()
    }
}

impl std::fmt::Display for InputKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_globs())
    }
}
