//! Properties of log groups.

use bolero::check;

use crate::actions::protocol::{
    Annotation, Level, Protocol, ProtocolError, Title, WorkflowCommand,
};

#[test]
fn a_group_wraps_what_is_logged_inside_it_and_ends_on_drop() {
    check!()
        .with_type::<(Title, Vec<(Level, Annotation)>)>()
        .for_each(|(title, inside)| {
            let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
            {
                let mut group = protocol.group(title)?;
                for (level, annotation) in inside {
                    group.annotate(*level, annotation)?;
                }
            }
            let log = String::from_utf8_lossy(&protocol.into_parts().log)
                .into_owned();
            let read: Vec<WorkflowCommand> =
                log.lines().map(str::parse).collect::<Result<_, _>>()?;
            let mut expected = vec![WorkflowCommand::Group(title.clone())];
            expected.extend(inside.iter().map(|(level, annotation)| {
                WorkflowCommand::Annotation(*level, annotation.clone())
            }));
            expected.push(WorkflowCommand::EndGroup);
            assert_eq!(read, expected);
            Ok::<(), ProtocolError>(())
        });
}
