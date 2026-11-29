//! Properties of the log commands.

use bolero::check;

use crate::protocol::{
    Annotation, Level, Protocol, ProtocolError, WorkflowCommand,
};

#[test]
fn an_annotation_is_one_line_that_reads_back_whole() {
    check!().with_type::<(Level, Annotation)>().for_each(
        |(level, annotation)| {
            let one_line = annotation
                .end_line
                .is_none_or(|end| annotation.line == Some(end));
            let placed = Annotation {
                end_line: annotation.line.and(annotation.end_line),
                col: annotation.line.and(annotation.col).filter(|_| one_line),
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
