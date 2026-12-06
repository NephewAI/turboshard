//! The literal scan over arbitrary JSONC-looking text.

use bolero::check;
use bolero_generator::{TypeGenerator, one_value_of};

use super::support::char_at;
use crate::commands::plan::tag_sites::literal_scan::LiteralScan;
use turboshard_config::SourceText;

/// A character that matters to a JSONC scan.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct LiteralPiece(
    #[generator(one_value_of([
        '"', '/', '*', '\\', '\n', '{', '}', '[', ']', ',', ':', 'a', 'é',
    ]))]
    char,
);

#[test]
fn a_literal_starts_where_its_location_says() {
    check!()
        .with_type::<Vec<LiteralPiece>>()
        .for_each(|pieces| {
            let text: String = pieces.iter().map(|piece| piece.0).collect();
            let source = SourceText::from(text.clone());
            for literal in LiteralScan::scan_value_literals(&text) {
                let place =
                    source.locate_offset(&String::from("t"), literal.at);
                let at = char_at(&text, place.line.0, place.column.0);
                assert_eq!(at, Some('"'), "{text:?} {literal:?}");
                assert!(literal.quoted.starts_with('"'));
            }
        });
}
