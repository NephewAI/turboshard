//! Properties of the version guard over generated package.json and lockfiles.

mod case;

use bolero::check;

use self::case::VersionCase;
use super::{TurboVersion, VersionError};

#[test]
fn the_pinned_version_is_what_the_files_say_it_is() {
    check!().with_type::<VersionCase>().for_each(|case| {
        let said = case.ask_version_check();
        let agrees = said
            .as_ref()
            .is_ok_and(|said| case.agrees_with_pin(&said.pinned));
        assert!(agrees, "{case:?} {said:?}");
    });
}

#[test]
fn the_guard_refuses_exactly_a_pin_that_is_not_the_linked_turbo() {
    check!().with_type::<VersionCase>().for_each(|case| {
        let checked = case.ask_version_check().map(|said| said.checked);
        let Ok(checked) = checked else {
            return;
        };
        let refused = matches!(checked, Err(VersionError::Mismatch { .. }));
        assert_eq!(refused, case.has_mismatch(), "{case:?}");
        let error = checked.err();
        let text = error.as_ref().map(ToString::to_string);
        assert_eq!(text.is_some(), error.is_some());
        let advice = error.and_then(|error| error.suggested_fix());
        assert_eq!(advice.is_some(), case.has_mismatch());
    });
}

#[test]
fn a_turbo_version_prints_its_text() {
    check!().with_type::<TurboVersion>().for_each(|version| {
        assert_eq!(version.to_string(), version.0);
    });
}
