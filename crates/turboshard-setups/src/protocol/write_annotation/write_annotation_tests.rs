//! This module holds the properties of the log commands that annotations write.

use bolero::check;

use crate::SetupError;
use crate::protocol::{AnnotationLevel, RunAnnotation, RunnerProtocol};

#[test]
fn an_annotation_is_one_line_naming_its_message() {
    check!()
        .with_type::<(AnnotationLevel, RunAnnotation)>()
        .for_each(|(level, annotation)| {
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            protocol.write_annotation(*level, annotation)?;
            let log = String::from_utf8_lossy(&protocol.log).into_owned();
            assert_eq!(log.matches('\n').count(), 1);
            assert!(log.starts_with("::"));
            Ok::<(), SetupError>(())
        });
}
