//! The literal scan over arbitrary JSONC-looking text.

use bolero::check;
use bolero_generator::{TypeGenerator, one_value_of};

use super::support::char_at;
use crate::commands::plan::tag_site::cursor::Spot;
use crate::commands::plan::tag_site::literal::Literals;

/// A character that matters to a JSONC scan.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Piece(
    #[generator(one_value_of([
        '"', '/', '*', '\\', '\n', '{', '}', '[', ']', ',', ':', 'a', 'é',
    ]))]
    char,
);

#[test]
fn a_literal_starts_where_its_spot_says() {
    check!().with_type::<Vec<Piece>>().for_each(|pieces| {
        let text: String = pieces.iter().map(|piece| piece.0).collect();
        for literal in Literals::of(&text) {
            let Spot { line, column } = literal.spot;
            let at = char_at(&text, line.0, column.0);
            assert_eq!(at, Some('"'), "{text:?} {literal:?}");
            assert!(literal.quoted.starts_with('"'));
        }
    });
}
