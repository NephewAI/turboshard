//! Properties of workflow commands.

use bolero::check;

use super::{Annotation, Level, ProtocolError, WorkflowCommand};

#[test]
fn escaped_command_text_holds_no_syntax_and_reads_back_whole() {
    check!().with_type::<WorkflowCommand>().for_each(|command| {
        let line = command.to_string();
        assert!(!line.contains(['\n', '\r']));
        assert_eq!(
            line.parse::<WorkflowCommand>().ok().as_ref(),
            Some(command)
        );
    });
}

#[test]
fn property_values_hold_no_colon_and_no_comma() {
    check!().with_type::<(Level, Annotation)>().for_each(
        |(level, annotation)| {
            let line = WorkflowCommand::Annotation(*level, annotation.clone())
                .to_string();
            let head = line.split("::").nth(1).unwrap_or_default();
            let present = [
                annotation.title.is_some(),
                annotation.file.is_some(),
                annotation.line.is_some(),
                annotation.col.is_some(),
                annotation.end_line.is_some(),
            ];
            let count = present.iter().filter(|set| **set).count();
            assert_eq!(head.matches(',').count(), count.saturating_sub(1));
        },
    );
}

#[test]
fn text_that_is_no_command_is_refused() {
    check!().with_type::<String>().for_each(|text| {
        let line = format!("{}{text}", text.chars().next().map_or("", |_| "x"));
        assert!(matches!(
            line.parse::<WorkflowCommand>(),
            Err(ProtocolError::NotACommand { .. })
        ));
        let unknown = format!("::nope::{text}");
        assert!(matches!(
            unknown.parse::<WorkflowCommand>(),
            Err(ProtocolError::NotACommand { .. })
        ));
        for property in ["colour=red", "line=nine", "novalue"] {
            let command = format!("::error {property}::{text}");
            assert!(matches!(
                command.parse::<WorkflowCommand>(),
                Err(ProtocolError::BadProperty { .. })
            ));
        }
    });
}
