//! Archives and names for the fetch properties.

use std::path::{Path, PathBuf};

use bolero::TypeGenerator;

use super::super::Remote;
use crate::actions::api::{GitRef, Owner, RepoName};

/// A character of a name, most of them a path's trouble.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Piece {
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
pub(super) struct Chars(Vec<Piece>);

impl Chars {
    /// The text the pieces spell.
    pub(super) fn text(&self) -> String {
        let spell = |piece: &Piece| match piece {
            Piece::Letter => 'a',
            Piece::Dot => '.',
            Piece::Slash => '/',
            Piece::Backslash => '\\',
            Piece::Dash => '-',
            Piece::Under => '_',
            Piece::Percent => '%',
            Piece::Nul => '\0',
        };
        self.0.iter().map(spell).collect()
    }
}

/// The directory of owner, repo and ref text, when the names are valid.
pub(super) fn cache_dir(
    cache: &Path,
    key: &(Chars, Chars, Chars),
) -> Option<PathBuf> {
    let owner: Owner = key.0.text().parse().ok()?;
    let repo: RepoName = key.1.text().parse().ok()?;
    Some(Remote::cache_dir(
        cache,
        &owner,
        &repo,
        &GitRef(key.2.text()),
    ))
}
