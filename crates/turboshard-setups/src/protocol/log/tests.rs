//! Properties of the log commands.

use bolero::check;

use crate::protocol::{
    AnnotationLevel, ProtocolError, RunAnnotation, RunnerProtocol,
    WorkflowCommand,
};

#[test]
fn an_annotation_is_one_line_that_reads_back_whole() {
    check!()
        .with_type::<(AnnotationLevel, RunAnnotation)>()
        .for_each(|(level, annotation)| {
            let one_line = annotation
                .end_line
                .is_none_or(|end| annotation.line == Some(end));
            let placed = RunAnnotation {
                end_line: annotation.line.and(annotation.end_line),
                col: annotation.line.and(annotation.col).filter(|_| one_line),
                end_column: None,
                ..annotation.clone()
            };
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            protocol.write_annotation(*level, &placed)?;
            let log = String::from_utf8_lossy(&protocol.into_parts().log)
                .into_owned();
            assert_eq!(log.matches('\n').count(), 1);
            let read = log.trim_end_matches('\n').parse::<WorkflowCommand>()?;
            let expected = RunAnnotation {
                end_column: placed.col,
                ..placed
            };
            assert_eq!(read, WorkflowCommand::RunAnnotation(*level, expected));
            Ok::<(), ProtocolError>(())
        });
}
