//! Builds downloaded, verified and installed by the script.

use std::io;

use bolero::{check, produce};

use super::support::{Pin, Seen, TARGETS, TURBOS, Tamper, case, key, pick};

#[test]
fn a_build_is_downloaded_verified_installed_and_run_with_its_exit_code() {
    let pins = [Pin::Built, Pin::Unbuilt, Pin::Range, Pin::Absent];
    let cases = (0..pins.len(), 0..3u8, 0..TARGETS.len(), 0..TURBOS.len());
    check!().with_generator(cases).exhaustive().for_each(
        |(pin, code, target, built)| -> io::Result<()> {
            let resolved = pick(&pins, *pin)?.resolve(pick(&TURBOS, *built)?);
            let case = case(*code, Tamper::Nothing, resolved.written)?;
            let key = key(resolved.runs, pick(&TARGETS, *target)?);
            let output = case.run(
                "Linux",
                if *target == 0 { "X64" } else { "ARM64" },
                &[],
            );
            assert_eq!(output.status.code(), Some(i32::from(*code)));
            assert_eq!(case.server.hits(case.id, &key), 1);
            let installed = String::from_utf8_lossy(&std::fs::read(
                case.cache().installed(&key),
            )?)
            .into_owned();
            assert!(installed.ends_with(&format!("# {key}\n")));
            assert_eq!(case.cache().strays(&key), 0);
            assert_eq!(case.seen().as_deref(), Some("ran"));
            Ok(())
        },
    );
}

#[test]
fn a_build_that_does_not_match_its_checksums_is_refused_and_never_installed() {
    let tampers = [(Tamper::Archive, "gz"), (Tamper::Binary, "bin")];
    check!()
        .with_generator((0..TURBOS.len(), 0..TARGETS.len(), 0..tampers.len()))
        .exhaustive()
        .for_each(|(turbo, target, tamper)| -> io::Result<()> {
            let built = pick(&TURBOS, *turbo)?;
            let (tamper, field) = pick(&tampers, *tamper)?;
            let case = case(0, tamper, Some(built))?;
            let key = key(built, pick(&TARGETS, *target)?);
            let output = case.run(
                "Linux",
                if *target == 0 { "X64" } else { "ARM64" },
                &[],
            );
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert!(
                stdout.starts_with(&format!(
                    "::error title=turboshard::turboshard-{key} ({field}): \
                     checksum "
                )),
                "{stdout}"
            );
            let installed = case.cache().installed(&key);
            assert!(!installed.exists() && case.seen().is_none());
            assert_eq!(case.cache().strays(&key), 0);
            Ok(())
        });
}

#[test]
fn a_binary_in_the_tool_cache_that_is_not_the_recorded_one_is_never_run() {
    check!()
        .with_generator((0..TURBOS.len(), produce::<bool>()))
        .exhaustive()
        .for_each(|(turbo, installed_first)| -> io::Result<()> {
            let built = pick(&TURBOS, *turbo)?;
            let case = case(0, Tamper::Nothing, Some(built))?;
            let key = key(built, TARGETS[0]);
            if *installed_first {
                let first = case.run("Linux", "X64", &[]);
                assert_eq!(first.status.code(), Some(0));
            }
            case.cache().plant(&key)?;
            let output = case.run("Linux", "X64", &[]);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert!(
                stdout.starts_with(&format!(
                    "::error title=turboshard::turboshard-{key} (bin): \
                     checksum "
                )),
                "{stdout}"
            );
            assert_ne!(case.seen().as_deref(), Some("planted"));
            Ok(())
        });
}

#[test]
fn the_launcher_hands_the_binary_the_whole_environment_and_its_exit_code() {
    let names = [
        "ACTIONS_RUNTIME_TOKEN",
        "ACTIONS_CACHE_URL",
        "INPUT_DEFER-TO",
    ];
    let values = ["", "a b", "x=y", "€"];
    check!()
        .with_generator((0..names.len(), 0..values.len(), 0..3u8))
        .exhaustive()
        .for_each(|(name, value, code)| -> io::Result<()> {
            let case = case(*code, Tamper::Nothing, Some(TURBOS[1]))?;
            let (name, value) = (pick(&names, *name)?, pick(&values, *value)?);
            let output = case.run("Linux", "X64", &[(name, value)]);
            assert_eq!(output.status.code(), Some(i32::from(*code)));
            let seen = Seen(&case).env().unwrap_or_default();
            assert!(seen.lines().any(|line| line == format!("{name}={value}")));
            Ok(())
        });
}
