//! This module holds the properties of splitting text at its `${{ }}`
//! expressions.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::TemplatePiece;

/// A part of the body of an expression.
#[derive(Debug, TypeGenerator)]
enum BodyPart {
    /// Text with no quote and no brace.
    Bare(String),
    /// A quoted string, which may hold `}}`.
    Quoted(String, bool),
}

impl BodyPart {
    /// Renders the part as it is written in an expression.
    fn render_part(&self) -> String {
        match self {
            Self::Bare(text) => {
                text.chars().filter(|c| !matches!(c, '\'' | '}')).collect()
            }
            Self::Quoted(text, braces) => {
                let braces = if *braces { "}}" } else { "" };
                format!("'{}{braces}'", text.replace('\'', "''"))
            }
        }
    }
}

/// Plain text followed by an expression.
#[derive(Debug, TypeGenerator)]
struct TextBeforeExpression {
    /// The text before the expression.
    before: String,
    /// The parts of the body of the expression.
    parts: Vec<BodyPart>,
}

impl TextBeforeExpression {
    /// Renders the plain text, which holds no `$`, and the expression body.
    fn render_text_and_body(&self) -> (String, String) {
        let body = self.parts.iter().map(BodyPart::render_part).collect();
        (self.before.replace('$', ""), body)
    }
}

#[test]
fn every_expression_is_found_exactly_between_the_plain_text() {
    check!()
        .with_type::<(Vec<TextBeforeExpression>, String)>()
        .for_each(|(chunks, tail)| {
            let rendered: Vec<(String, String)> = chunks
                .iter()
                .map(TextBeforeExpression::render_text_and_body)
                .collect();
            let tail = tail.replace('$', "");
            let text: String = rendered
                .iter()
                .map(|(before, body)| format!("{before}${{{{{body}}}}}"))
                .chain([tail.clone()])
                .collect();
            let want: Vec<TemplatePiece<'_>> = rendered
                .iter()
                .flat_map(|(before, body)| {
                    [
                        (!before.is_empty())
                            .then_some(TemplatePiece::Plain(before)),
                        Some(TemplatePiece::Expression(body)),
                    ]
                })
                .flatten()
                .chain(
                    (!tail.is_empty()).then_some(TemplatePiece::Plain(&tail)),
                )
                .collect();
            assert_eq!(TemplatePiece::split_template(&text).ok(), Some(want));
        });
}

#[test]
fn any_text_splits_into_pieces_that_write_it_back_or_is_unclosed() {
    check!().with_type::<String>().for_each(|text| {
        let written = TemplatePiece::split_template(text).map(|pieces| {
            pieces
                .iter()
                .map(|piece| match piece {
                    TemplatePiece::Plain(plain) => (*plain).to_owned(),
                    TemplatePiece::Expression(body) => {
                        format!("${{{{{body}}}}}")
                    }
                })
                .collect::<String>()
        });
        assert!(written.is_err() || written.ok().as_ref() == Some(text));
    });
}

#[test]
fn an_expression_with_no_end_is_unclosed() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(before, body)| {
            let before = before.replace('$', "");
            let body = body.replace('}', "");
            let text = format!("{before}${{{{{body}");
            assert!(TemplatePiece::split_template(&text).is_err());
        });
}
