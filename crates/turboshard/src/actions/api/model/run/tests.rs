//! Properties of run statuses.

use bolero::check;

use super::RunStatus;

#[test]
fn a_status_is_named_by_its_filter_and_no_other_text_names_one() {
    check!()
        .with_type::<(RunStatus, String)>()
        .for_each(|(status, other)| {
            assert_eq!(RunStatus::named(status.filter()), Some(*status));
            let known = RunStatus::ALL.iter().any(|s| s.filter() == other);
            assert_eq!(RunStatus::named(other).is_some(), known);
        });
}
