//! Properties of reading a pin and checking it against the linked version in
//! generated repositories.

mod version_case;

use bolero::check;

use self::version_case::VersionCase;
use super::PinSource;
use crate::TurboError;

#[test]
fn a_pin_is_what_the_files_say_and_refused_exactly_when_not_linked() {
    check!().with_type::<VersionCase>().for_each(|case| {
        let read = case.write_root().map(|written| written.read_pin());
        let Ok(read) = read else {
            return;
        };
        assert!(case.agrees_with_pin(&read), "{case:?} {read:?}");
        let source = read.as_ref().ok().map(|found| &found.source);
        let file = match source {
            Some(PinSource::Lockfile(name)) => name.as_str(),
            _ => "package.json",
        };
        let said = source.map(ToString::to_string);
        assert!(said.is_none_or(|said| said.contains(file)), "{read:?}");
        let checked = read.and_then(|pin| pin.ensure_is_linked());
        let refused =
            matches!(checked, Err(TurboError::VersionMismatch { .. }));
        assert_eq!(refused, case.has_mismatch(), "{case:?}");
    });
}
