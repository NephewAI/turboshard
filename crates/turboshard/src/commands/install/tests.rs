//! Properties of the install command.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use bolero::check;

use super::*;
use crate::commands::tests::support::{CaseError, CommandRunCase};
use turboshard_setups::protocol::{EntryFile, EntryKeys, PathFile};

#[test]
fn the_binary_is_put_on_the_path_and_its_location_is_the_bin_output() {
    check!().with_type::<String>().for_each(|directory| {
        let directory = directory.replace(['/', '\n', '\r', '\u{feff}'], "_");
        let binary = format!("{directory}/turboshard");
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        InstallCommand::write_path_and_bin_output(
            &mut protocol,
            Path::new(&binary),
        )?;
        let parts = protocol.into_parts();
        let outputs = String::from_utf8_lossy(&parts.outputs).into_owned();
        let paths = String::from_utf8_lossy(&parts.path).into_owned();
        let latest = outputs
            .parse::<EntryFile>()?
            .latest_values(EntryKeys::IgnoreCase);
        assert_eq!(
            latest.get("bin").map(ToString::to_string),
            Some(binary.clone())
        );
        let expected = Some(directory.as_str()).filter(|dir| !dir.is_empty());
        assert_eq!(
            PathFile::from(paths.as_str()).directory_paths(),
            [PathBuf::from(expected.unwrap_or("/"))]
        );
        let resolved = PathFile::from(paths.as_str())
            .directory_paths()
            .iter()
            .map(|dir| dir.join("turboshard"))
            .collect::<Vec<_>>();
        assert_eq!(resolved, [PathBuf::from(&binary)]);
        Ok::<(), InstallError>(())
    });
}

#[test]
fn a_directory_a_line_cannot_hold_is_refused_before_anything_is_written() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(before, after)| {
            let binary = format!("{before}\n{after}/turboshard");
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            let published = InstallCommand::write_path_and_bin_output(
                &mut protocol,
                Path::new(&binary),
            );
            let bad_path: Result<(), InstallError> =
                Err(InstallError::RunnerProtocol(ProtocolError::BadPath));
            assert_eq!(format!("{published:?}"), format!("{bad_path:?}"));
            assert!(protocol.into_parts().outputs.is_empty());
        });
}

#[test]
fn a_path_that_is_not_text_is_refused_before_anything_is_written() {
    check!().with_type::<Vec<u8>>().for_each(|bytes| {
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        let path = Path::new(OsStr::from_bytes(bytes));
        let published =
            InstallCommand::write_path_and_bin_output(&mut protocol, path);
        if std::str::from_utf8(bytes).is_err() {
            assert!(matches!(published, Err(InstallError::BadBinaryPath)));
            assert!(protocol.into_parts().outputs.is_empty());
        }
    });
}

#[test]
fn without_the_running_binary_install_fails_and_writes_nothing() {
    check!()
        .with_type::<CommandRunCase>()
        .with_iterations(8)
        .for_each(|run| {
            let directory = tempfile::tempdir()?;
            let environment = run.build_environment(Some(directory.path()))?;
            let failed = InstallCommand::put_binary_on_path(&environment);
            assert!(matches!(failed, Err(InstallError::NoExecutable)));
            let outputs =
                std::fs::read_to_string(directory.path().join("output"));
            assert_eq!(outputs?, "");
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_binary_not_named_turboshard_is_refused_before_anything_is_written() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(directory, name)| {
            let directory = directory.replace(['/', '\n'], "_");
            let name = name.replace(['/', '\n'], "_");
            let binary = format!("{directory}/{name}");
            let mut protocol =
                RunnerProtocol::new(vec![], vec![], vec![], vec![]);
            let published = InstallCommand::write_path_and_bin_output(
                &mut protocol,
                Path::new(&binary),
            );
            assert_eq!(
                published.is_ok(),
                Path::new(&binary).file_name()
                    == Some(OsStr::new("turboshard"))
            );
            assert_eq!(
                protocol.into_parts().outputs.is_empty(),
                published.is_err()
            );
        });
}
