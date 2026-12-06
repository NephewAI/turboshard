//! Properties of run statuses.

use bolero::check;

use super::RunStatus;

#[test]
fn a_status_is_named_by_its_filter_and_no_other_text_names_one() {
    check!()
        .with_type::<(RunStatus, String)>()
        .for_each(|(status, other)| {
            assert_eq!(
                RunStatus::find_by_filter(status.filter_text()),
                Some(*status)
            );
            let known = RunStatus::ALL.iter().any(|s| s.filter_text() == other);
            assert_eq!(RunStatus::find_by_filter(other).is_some(), known);
        });
}
