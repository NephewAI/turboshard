//! This module holds the properties of the log that a setup holds back.

use bolero::check;

use super::RunLog;

#[test]
fn raw_output_is_kept_and_ended_by_a_line_break_unless_empty() {
    check!()
        .with_type::<(String, bool)>()
        .for_each(|(text, ended)| {
            let output = if *ended {
                format!("{text}\n")
            } else {
                text.clone()
            };
            let mut log = RunLog::default();
            log.push_raw_output(&output);
            assert!(log.text.starts_with(&output));
            assert_eq!(log.text.is_empty(), output.is_empty());
            assert!(output.is_empty() || log.text.ends_with('\n'));
            assert_eq!(log.text.lines().count(), output.lines().count());
        });
}
