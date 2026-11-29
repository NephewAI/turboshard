//! The literal scan over arbitrary JSONC-looking text.

use bolero::check;
use bolero_generator::{TypeGenerator, one_value_of};

use super::support::char_at;
use crate::commands::plan::tag_site::literal::Literals;
use turboshard_config::SourceText;

/// A character that matters to a JSONC scan.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Piece(
    #[generator(one_value_of([
        '"', '/', '*', '\\', '\n', '{', '}', '[', ']', ',', ':', 'a', 'é',
    ]))]
    char,
);

#[test]
fn a_literal_starts_where_its_location_says() {
    check!().with_type::<Vec<Piece>>().for_each(|pieces| {
        let text: String = pieces.iter().map(|piece| piece.0).collect();
        let source = SourceText::from(text.clone());
        for literal in Literals::of(&text) {
            let place = source.source_place_at(&String::from("t"), literal.at);
            let at = char_at(&text, place.line.0, place.column.0);
            assert_eq!(at, Some('"'), "{text:?} {literal:?}");
            assert!(literal.quoted.starts_with('"'));
        }
    });
}
