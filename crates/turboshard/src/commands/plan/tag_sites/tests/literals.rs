//! The literal scan over arbitrary JSONC-looking text.

use bolero::check;
use bolero_generator::{TypeGenerator, one_value_of};

use crate::commands::plan::tag_sites::literal_scan::LiteralScan;

/// A character that matters to a JSONC scan.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct LiteralPiece(
    #[generator(one_value_of([
        '"', '/', '*', '\\', '\n', '{', '}', '[', ']', ',', ':', 'a', 'é',
    ]))]
    char,
);

#[test]
fn a_literal_spans_its_quoted_text() {
    check!()
        .with_type::<Vec<LiteralPiece>>()
        .for_each(|pieces| {
            let text: String = pieces.iter().map(|piece| piece.0).collect();
            for literal in LiteralScan::scan_value_literals(&text) {
                let from = text.get(literal.at.offset()..);
                assert!(
                    from.is_some_and(|rest| rest.starts_with(literal.quoted)),
                    "{text:?} {literal:?}"
                );
                assert_eq!(literal.at.len(), literal.quoted.len());
                assert!(literal.quoted.starts_with('"'));
            }
        });
}
