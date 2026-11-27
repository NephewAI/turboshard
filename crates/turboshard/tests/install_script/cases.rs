//! The action's install script against a local release server.

mod support;

use std::io;

use bolero::{check, produce};

use self::support::{TARGETS, TURBOS, case, key, pick};

/// A pin in the repository's package.json.
#[derive(Debug, Clone, Copy)]
enum Pin {
    /// A turbo version with a build.
    Built,
    /// An exact turbo version no build exists for.
    Unbuilt,
    /// A range, which names no exact turbo.
    Range,
    /// No turbo dependency at all.
    Absent,
}

/// What a pin writes, the turbo whose build runs, and the mismatch the binary is told.
struct Resolved {
    /// The package.json dependency, if any.
    written: Option<&'static str>,
    /// The turbo version of the build that should run.
    runs: &'static str,
    /// `TURBOSHARD_NO_MATCHING_BUILD`, if it should be set.
    mismatch: Option<&'static str>,
}

impl Pin {
    /// What this pin leads to, given the version a built pin names.
    fn resolve(self, built: &'static str) -> Resolved {
        let newest = "2.11.13";
        match self {
            Self::Built => Resolved {
                written: Some(built),
                runs: built,
                mismatch: None,
            },
            Self::Unbuilt => Resolved {
                written: Some("2.11.99"),
                runs: newest,
                mismatch: Some("2.11.99"),
            },
            Self::Range => Resolved {
                written: Some("^2.11.0"),
                runs: newest,
                mismatch: Some("range"),
            },
            Self::Absent => Resolved {
                written: None,
                runs: newest,
                mismatch: Some("range"),
            },
        }
    }
}

/// The inputs the runner would put in the script.
const INPUTS: &str = r#"{"command":"run","shard":"{\"name\":\"a b\"}"}"#;

#[test]
fn a_build_is_downloaded_verified_installed_and_run_with_its_exit_code() {
    let pins = [Pin::Built, Pin::Unbuilt, Pin::Range, Pin::Absent];
    let cases = (0..pins.len(), 0..3u8, 0..TARGETS.len(), 0..TURBOS.len());
    check!().with_generator(cases).exhaustive().for_each(
        |(pin, code, target, built)| -> io::Result<()> {
            let resolved = pick(&pins, *pin)?.resolve(pick(&TURBOS, *built)?);
            let case = case(*code, false, resolved.written)?;
            let key = key(resolved.runs, pick(&TARGETS, *target)?);
            let output = case.run(
                "Linux",
                if *target == 0 { "X64" } else { "ARM64" },
                &[],
            );
            assert_eq!(output.status.code(), Some(i32::from(*code)));
            assert_eq!(case.server.hits(case.id, &key), 1);
            let installed =
                String::from_utf8_lossy(&std::fs::read(case.installed(&key))?)
                    .into_owned();
            assert!(installed.ends_with(&format!("# {key}\n")));
            assert!(!case.installed(&key).with_extension("partial").exists());
            let seen =
                format!("{INPUTS}|{}", resolved.mismatch.unwrap_or("unset"));
            assert_eq!(case.seen().as_deref(), Some(seen.as_str()));
            Ok(())
        },
    );
}

#[test]
fn a_build_that_does_not_match_its_checksum_is_refused_and_never_installed() {
    check!()
        .with_generator((0..TURBOS.len(), 0..TARGETS.len()))
        .exhaustive()
        .for_each(|(turbo, target)| -> io::Result<()> {
            let built = pick(&TURBOS, *turbo)?;
            let case = case(0, true, Some(built))?;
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
                    "::error title=turboshard::turboshard-{key}: checksum "
                )),
                "{stdout}"
            );
            assert!(!case.installed(&key).exists() && case.seen().is_none());
            Ok(())
        });
}

#[test]
fn a_build_already_in_the_tool_cache_is_not_downloaded_again() {
    check!().with_generator(0..3u8).exhaustive().for_each(
        |code| -> io::Result<()> {
            let case = case(*code, false, Some(TURBOS[1]))?;
            let key = key(TURBOS[1], TARGETS[0]);
            let first = case.run("Linux", "X64", &[]);
            let second = case.run("Linux", "X64", &[]);
            let expected = Some(i32::from(*code));
            assert_eq!(
                (first.status.code(), second.status.code()),
                (expected, expected)
            );
            assert_eq!(case.server.hits(case.id, &key), 1);
            Ok(())
        },
    );
}

#[test]
fn a_prebuilt_binary_runs_with_no_lookup_and_no_download() {
    check!().with_generator(0..3u8).exhaustive().for_each(
        |code| -> io::Result<()> {
            let case = case(*code, false, None)?;
            let prebuilt = case.path("prebuilt");
            std::fs::write(&prebuilt, support::binary("prebuilt", *code))?;
            let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
            std::fs::set_permissions(&prebuilt, mode)?;
            std::fs::remove_file(case.path("action/checksums.json"))?;
            let bin = prebuilt.to_string_lossy().into_owned();
            let output =
                case.run("macOS", "ARM64", &[("TURBOSHARD_BIN", bin.as_str())]);
            assert_eq!(output.status.code(), Some(i32::from(*code)));
            assert!(case.seen().is_some_and(|seen| seen.starts_with(INPUTS)));
            Ok(())
        },
    );
}

#[test]
fn any_other_runner_gets_one_clean_error_line() {
    let odd = ["%", "a\nb", "100%0A", "x\r\ny", "", "::error::z"];
    check!()
        .with_generator((0..odd.len(), 0..odd.len()))
        .exhaustive()
        .for_each(|(o, a)| -> io::Result<()> {
            let case = case(0, false, Some(TURBOS[1]))?;
            let output = case.run(pick(&odd, *o)?, pick(&odd, *a)?, &[]);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(stdout.lines().count(), 1, "{stdout}");
            assert!(stdout.starts_with(
                "::error title=turboshard::no turboshard build for "
            ));
            assert!(case.seen().is_none());
            Ok(())
        });
}

#[test]
fn the_supported_targets_are_exactly_linux_on_x64_and_arm64() {
    let systems = ["Linux", "macOS", "Windows"];
    let chips = ["X64", "ARM64", "ARM", "X86"];
    let cases = (0..systems.len(), 0..chips.len(), produce::<bool>());
    check!().with_generator(cases).exhaustive().for_each(
        |(o, a, _)| -> io::Result<()> {
            let (os, arch) = (pick(&systems, *o)?, pick(&chips, *a)?);
            let case = case(0, false, Some(TURBOS[1]))?;
            let output = case.run(os, arch, &[]);
            let supported = os == "Linux" && (arch == "X64" || arch == "ARM64");
            assert_eq!(output.status.code() == Some(0), supported);
            Ok(())
        },
    );
}
