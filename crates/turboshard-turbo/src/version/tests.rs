//! Properties of reading and checking a pinned version in generated repositories.

mod version_case;

use bolero::check;

use self::version_case::{VersionCase, WrittenRoot};
use super::{PinSource, TurboVersion, VersionError};

#[test]
fn the_pinned_version_is_what_the_files_say_it_is() {
    check!().with_type::<VersionCase>().for_each(|case| {
        let written = case.write_root();
        let read = written.as_ref().map(WrittenRoot::read_pin);
        let agrees = read
            .as_ref()
            .is_ok_and(|pinned| case.agrees_with_pin(pinned));
        assert!(agrees, "{case:?} {read:?}");
        let found = read.as_ref().ok().and_then(|pinned| pinned.as_ref().ok());
        let names_file = found.is_none_or(|found| {
            let file = match &found.source {
                PinSource::Lockfile(name) => name.as_str(),
                _ => "package.json",
            };
            found.source.to_string().contains(file)
        });
        assert!(names_file, "{read:?}");
    });
}

#[test]
fn a_pin_is_refused_exactly_when_it_is_not_the_linked_turbo() {
    check!().with_type::<VersionCase>().for_each(|case| {
        let written = case.write_root();
        let checked = written.as_ref().map(WrittenRoot::check_pin);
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
