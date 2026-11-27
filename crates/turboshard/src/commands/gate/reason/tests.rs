//! Properties of the reasons' wording.

use bolero::check;

use super::Reason;

#[test]
fn a_reason_reads_as_a_sentence_naming_its_jobs() {
    check!().with_type::<Reason>().for_each(|reason| {
        let text = reason.to_string();
        match reason {
            Reason::Requested(message) => assert_eq!(text, message.to_string()),
            Reason::AllSucceeded => assert!(text.contains("succeeded")),
            Reason::JobsFailed(jobs)
            | Reason::Replaced(jobs)
            | Reason::CancelledWithNoNewerRun(jobs) => {
                assert!(text.contains(&jobs.to_string()));
            }
            Reason::PlanDidNotRun { result } => {
                assert!(text.contains(&result.to_string()));
            }
        }
    });
}
