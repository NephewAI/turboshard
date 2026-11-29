//! Archives and names for the fetch properties.

use std::path::{Path, PathBuf};

use bolero::TypeGenerator;

use super::super::RemoteAction;
use crate::{RepoName, RepoOwner};

/// A character of a name, most of them a path's trouble.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum SlugPiece {
    /// A letter.
    Letter,
    /// A dot.
    Dot,
    /// A slash.
    Slash,
    /// A backslash.
    Backslash,
    /// A dash.
    Dash,
    /// An underscore.
    Under,
    /// A percent sign.
    Percent,
    /// A NUL.
    Nul,
}

/// Text made of pieces.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub(super) struct SlugChars(Vec<SlugPiece>);

impl SlugChars {
    /// The text the pieces spell.
    pub(super) fn spell_name(&self) -> String {
        let spell = |piece: &SlugPiece| match piece {
            SlugPiece::Letter => 'a',
            SlugPiece::Dot => '.',
            SlugPiece::Slash => '/',
            SlugPiece::Backslash => '\\',
            SlugPiece::Dash => '-',
            SlugPiece::Under => '_',
            SlugPiece::Percent => '%',
            SlugPiece::Nul => '\0',
        };
        self.0.iter().map(spell).collect()
    }
}

/// The directory of owner, repo and ref text, when the names are valid.
pub(super) fn cache_dir(
    cache: &Path,
    key: &(SlugChars, SlugChars, SlugChars),
) -> Option<PathBuf> {
    let owner: RepoOwner = key.0.spell_name().parse().ok()?;
    let repo: RepoName = key.1.spell_name().parse().ok()?;
    Some(RemoteAction::cache_dir(
        cache,
        &owner,
        &repo,
        &key.2.spell_name(),
    ))
}
