//! Properties of the version guard over generated package.json and lockfiles.

mod case;

use bolero::check;

use self::case::Case;
use super::VersionError;
use crate::exit::{Classified, Exit};

#[test]
fn the_pinned_version_is_what_the_files_say_it_is() {
    check!().with_type::<Case>().for_each(|case| {
        let said = case.ask();
        let agrees = said.as_ref().is_ok_and(|said| case.agrees(&said.pinned));
        assert!(agrees, "{case:?} {said:?}");
    });
}

#[test]
fn the_guard_refuses_exactly_a_pin_that_is_not_the_linked_turbo() {
    check!().with_type::<Case>().for_each(|case| {
        let checked = case.ask().map(|said| said.checked);
        let Ok(checked) = checked else {
            return;
        };
        let refused = matches!(checked, Err(VersionError::Mismatch { .. }));
        assert_eq!(refused, case.mismatches(), "{case:?}");
        let error = checked.err();
        let text = error.as_ref().map(ToString::to_string);
        assert_eq!(text.is_some(), error.is_some());
        let exits = error.as_ref().map(Classified::exit);
        assert!(exits.is_none_or(|exit| exit == Exit::Turbo));
        let advice = error.and_then(|error| error.suggestion());
        assert_eq!(advice.is_some(), case.mismatches());
    });
}
