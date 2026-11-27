//! Properties of the summary's tables.

mod support;

use bolero::check;

use self::support::delimiters;

use super::*;

#[test]
fn every_row_has_as_many_cells_as_the_head_whatever_the_text() {
    check!()
        .with_type::<(Vec<String>, bool)>()
        .for_each(|(texts, code)| {
            let mut table = Table::new(&["A", "B", "C"]);
            let cell = |text: &String| {
                if *code {
                    Cell::code(text)
                } else {
                    Cell::text(text)
                }
            };
            table.push(texts.iter().take(3).map(cell).collect::<Vec<_>>());
            if texts.len() >= 3 {
                let shown = table.to_string();
                let lines: Vec<&str> = shown.lines().collect();
                assert_eq!(lines.len(), 3, "{shown:?}");
                assert!(lines.iter().all(|line| delimiters(line) == 4));
                assert!(!table.is_empty());
                assert_eq!(table.markdown().as_ref(), shown);
            }
        });
}
