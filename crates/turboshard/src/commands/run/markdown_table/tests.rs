//! Properties of the summary's tables.

mod support;

use bolero::check;
use bolero_generator::TypeGenerator;

use self::support::count_cell_delimiters;

use super::*;

#[test]
fn every_row_has_as_many_cells_as_the_head_whatever_the_text() {
    check!()
        .with_type::<(Vec<String>, bool)>()
        .for_each(|(texts, code)| {
            let mut table = MarkdownTable::new(&["A", "B", "C"]);
            assert!(table.is_empty());
            let cell = |text: &String| {
                if *code {
                    TableCell::from_code(text)
                } else {
                    TableCell::from(text.as_str())
                }
            };
            table.push_row(texts.iter().take(3).map(cell).collect::<Vec<_>>());
            assert!(!table.is_empty());
            if texts.len() >= 3 {
                let shown = table.to_string();
                let lines: Vec<&str> = shown.lines().collect();
                assert_eq!(lines.len(), 3, "{shown:?}");
                assert!(
                    lines.iter().all(|line| count_cell_delimiters(line) == 4)
                );
                assert_eq!(table.render_markdown().as_str(), shown);
            }
        });
}

/// A piece of cell text.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum MarkdownPiece {
    /// A pipe, which would split the cell.
    Pipe,
    /// Markup.
    Markup,
    /// A backtick, which would open a code span.
    Tick,
    /// A line break.
    Break,
    /// Plain text.
    Plain,
}

/// A piece as its text.
impl From<MarkdownPiece> for &'static str {
    fn from(piece: MarkdownPiece) -> Self {
        match piece {
            MarkdownPiece::Pipe => "|",
            MarkdownPiece::Markup => "<b>&</b>",
            MarkdownPiece::Tick => "`",
            MarkdownPiece::Break => "\r\n",
            MarkdownPiece::Plain => "text",
        }
    }
}

#[test]
fn a_cell_keeps_no_markup_pipe_tick_or_line_break_of_its_text() {
    check!()
        .with_type::<Vec<MarkdownPiece>>()
        .for_each(|pieces| {
            let text: String =
                pieces.iter().map(|piece| <&str>::from(*piece)).collect();
            let shown = TableCell::from(text.as_str()).to_string();
            assert!(!shown.contains(['<', '>', '`', '\r', '\n']));
            assert_eq!(count_cell_delimiters(&shown), 0);
            assert!(shown.matches('&').count() >= text.matches('&').count());
        });
}
