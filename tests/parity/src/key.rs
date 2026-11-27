//! Input keys: the globs one task lists as its inputs.

use std::iter::once;

use bolero_generator::TypeGenerator;

use crate::pattern::Pattern;

/// The inputs of one task: up to two includes, then a `!`-negation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct InputKey {
    /// The first include.
    pub first: Pattern,
    /// The second include, when there is one.
    pub second: Option<Pattern>,
    /// The negated glob, when there is one.
    pub negated: Option<Pattern>,
}

impl InputKey {
    /// A key of one include.
    #[must_use]
    pub fn of(pattern: Pattern) -> Self {
        Self {
            first: pattern,
            second: None,
            negated: None,
        }
    }

    /// A key of one include and one negation.
    #[must_use]
    pub fn without(include: Pattern, negated: Pattern) -> Self {
        Self {
            negated: Some(negated),
            ..Self::of(include)
        }
    }

    /// The globs as turbo.json lists them, negations last.
    #[must_use]
    pub fn globs(self) -> Vec<String> {
        let includes = once(self.first).chain(self.second);
        let negation =
            self.negated.map(|negated| format!("!{}", negated.glob()));
        includes
            .map(|include| include.glob().to_owned())
            .chain(negation)
            .collect()
    }

    /// Whether a glob in the key walks from a file, which the disk answers.
    #[must_use]
    pub fn walks_below_a_file(self) -> bool {
        once(self.first)
            .chain(self.second)
            .chain(self.negated)
            .any(Pattern::walks_from_a_file)
    }

    /// Every pattern alone, and the two broadest ones minus every pattern.
    #[must_use]
    pub fn battery() -> Vec<Self> {
        let alone = Pattern::ALL.iter().chain(Pattern::FILE_ROOTS);
        let broad = [Pattern::Everything, Pattern::EveryTs];
        let minus = Pattern::ALL.iter().flat_map(|negated| {
            broad.map(|include| Self::without(include, *negated))
        });
        alone
            .map(|pattern| Self::of(*pattern))
            .chain(minus)
            .collect()
    }
}

impl std::fmt::Display for InputKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.globs())
    }
}
