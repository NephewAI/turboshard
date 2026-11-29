//! Properties of the log commands.

use bolero::check;

use crate::actions::protocol::{
    Annotation, Level, Protocol, ProtocolError, WorkflowCommand,
};

#[test]
fn an_annotation_is_one_line_that_reads_back_whole() {
    check!().with_type::<(Level, Annotation)>().for_each(
        |(level, annotation)| {
            let placed = Annotation {
                col: annotation.line.and(annotation.col),
                end_line: None,
                end_column: None,
                ..annotation.clone()
            };
            let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
            protocol.annotate(*level, &placed)?;
            let log = String::from_utf8_lossy(&protocol.into_parts().log)
                .into_owned();
            assert_eq!(log.matches('\n').count(), 1);
            let read = log.trim_end_matches('\n').parse::<WorkflowCommand>()?;
            let expected = Annotation {
                end_column: placed.col,
                ..placed
            };
            assert_eq!(read, WorkflowCommand::Annotation(*level, expected));
            Ok::<(), ProtocolError>(())
        },
    );
}
