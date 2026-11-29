//! Properties of workflow commands.

use bolero::check;

use super::{Message, ProtocolError, Title, WorkflowCommand};

#[test]
fn group_and_mask_lines_read_back_whole() {
    check!().with_type::<String>().for_each(|text| {
        let line = |name| {
            actions_rs::WorkflowCommand::new(name)
                .message(text.as_str())
                .to_string()
        };
        assert_eq!(
            line("group").parse::<WorkflowCommand>().ok(),
            Some(WorkflowCommand::Group(Title::from(text.as_str())))
        );
        assert_eq!(
            line("add-mask").parse::<WorkflowCommand>().ok(),
            Some(WorkflowCommand::AddMask(Message::from(text.as_str())))
        );
        assert_eq!(
            line("endgroup").parse::<WorkflowCommand>().ok(),
            Some(WorkflowCommand::EndGroup)
        );
    });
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
