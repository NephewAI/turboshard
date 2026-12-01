//! Properties of the percent-encoded path segment.

use bolero::{TypeGenerator, check};

use super::PathSegment;
use turboshard_setups::RepoSlug;

/// A piece of a name, most of them a path's or URL's trouble.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum IdPiece {
    /// A letter.
    Letter,
    /// A dot.
    Dot,
    /// A slash.
    Slash,
    /// A percent sign.
    Percent,
    /// A dash.
    Dash,
    /// A backslash.
    Backslash,
}

impl IdPiece {
    /// The text of pieces.
    fn spell_pieces(pieces: &[Self]) -> String {
        let spell = |piece: &Self| match piece {
            Self::Letter => 'a',
            Self::Dot => '.',
            Self::Slash => '/',
            Self::Percent => '%',
            Self::Dash => '-',
            Self::Backslash => '\\',
        };
        pieces.iter().map(spell).collect()
    }
}

#[test]
fn a_repository_that_parses_names_no_path_segment_that_climbs() {
    check!()
        .with_type::<(Vec<IdPiece>, Vec<IdPiece>)>()
        .for_each(|(owner, name)| {
            let text = format!(
                "{}/{}",
                IdPiece::spell_pieces(owner),
                IdPiece::spell_pieces(name)
            );
            if let Ok(slug) = text.parse::<RepoSlug>() {
                let owner = PathSegment(&slug.owner.to_string()).to_string();
                let name = PathSegment(&slug.name.to_string()).to_string();
                let path = format!("/repos/{owner}/{name}/zipball");
                assert!(
                    path.split('/').all(|part| part != "." && part != "..")
                );
            }
        });
}

#[test]
fn a_segment_is_never_a_dot_or_two_whatever_it_holds() {
    check!()
        .with_type::<[Option<IdPiece>; 3]>()
        .exhaustive()
        .for_each(|pieces| {
            let pieces: Vec<IdPiece> =
                pieces.iter().flatten().copied().collect();
            let shown =
                PathSegment(&IdPiece::spell_pieces(&pieces)).to_string();
            assert!(!shown.contains('/') && shown != "." && shown != "..");
        });
}
