//! Builds the script finds in the tool cache or is handed.

use std::io;

use bolero::check;

use super::support::{TARGETS, TURBOS, Tamper, binary, case, key};

#[test]
fn a_build_already_in_the_tool_cache_is_not_downloaded_again() {
    check!().with_generator(0..3u8).exhaustive().for_each(
        |code| -> io::Result<()> {
            let case = case(*code, Tamper::Nothing, Some(TURBOS[1]))?;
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
            let case = case(*code, Tamper::Nothing, None)?;
            let prebuilt = case.path("prebuilt");
            std::fs::write(&prebuilt, binary("prebuilt", *code))?;
            let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
            std::fs::set_permissions(&prebuilt, mode)?;
            std::fs::remove_file(case.path("action/checksums.json"))?;
            let bin = prebuilt.to_string_lossy().into_owned();
            let output =
                case.run("macOS", "ARM64", &[("TURBOSHARD_BIN", bin.as_str())]);
            assert_eq!(output.status.code(), Some(i32::from(*code)));
            assert_eq!(case.seen().as_deref(), Some("unset"));
            Ok(())
        },
    );
}
