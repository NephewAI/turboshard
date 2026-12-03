//! Properties of the install command.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use bolero::check;

use super::*;
use crate::commands::ChosenCommand;
use crate::commands::tests::support::mock::run_case_on_runtime;
use crate::commands::tests::support::{CaseError, CommandRunCase};
use turboshard_setups::protocol::{EntryFile, NameComparison, PathFile};

#[test]
fn the_binary_is_put_on_the_path_and_its_location_is_the_bin_output() {
    check!().with_type::<String>().for_each(|directory| {
        let directory = directory.replace(['/', '\n', '\r', '\u{feff}'], "_");
        let binary = format!("{directory}/turboshard");
        let mut protocol = RunnerProtocol::new(vec![], vec![], vec![], vec![]);
        InstalledBinary::try_from(Path::new(&binary))
            .and_then(|installed| installed.put_on_path(&mut protocol))?;
        let parts = protocol.into_parts();
        let outputs = String::from_utf8_lossy(&parts.outputs).into_owned();
        let paths = String::from_utf8_lossy(&parts.path).into_owned();
        let latest = outputs
            .parse::<EntryFile>()?
            .latest_values(NameComparison::IgnoreCase);
        assert_eq!(
            latest.get("bin").map(ToString::to_string),
            Some(binary.clone())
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
            let published = InstalledBinary::try_from(Path::new(&binary))
                .and_then(|installed| installed.put_on_path(&mut protocol));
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
        let published = InstalledBinary::try_from(path)
            .and_then(|installed| installed.put_on_path(&mut protocol));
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
            let installing = ChosenCommand::Install.run_command(&environment);
            let failed = run_case_on_runtime(installing)?;
            let missing = |report: eyre::Report| {
                matches!(
                    report.downcast_ref::<InstallError>(),
                    Some(InstallError::NoExecutable)
                )
            };
            assert!(failed.is_err_and(missing));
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
            let published = InstalledBinary::try_from(Path::new(&binary))
                .and_then(|installed| installed.put_on_path(&mut protocol));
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
