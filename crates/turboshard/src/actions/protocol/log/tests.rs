//! Properties of the log commands.

use bolero::check;

use crate::actions::protocol::{
    Message, Protocol, ProtocolError, WorkflowCommand,
};
use crate::environment::Secret;

#[test]
fn every_nonblank_line_of_a_secret_is_masked() {
    check!().with_type::<Secret>().for_each(|secret| {
        let mut protocol = Protocol::new(vec![], vec![], vec![], vec![]);
        protocol.mask(secret)?;
        let log =
            String::from_utf8_lossy(&protocol.into_parts().log).into_owned();
        let read: Vec<WorkflowCommand> =
            log.lines().map(str::parse).collect::<Result<_, _>>()?;
        let expected: Vec<WorkflowCommand> = secret
            .as_ref()
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| WorkflowCommand::AddMask(Message::from(line)))
            .collect();
        assert_eq!(read, expected);
        Ok::<(), ProtocolError>(())
    });
}
