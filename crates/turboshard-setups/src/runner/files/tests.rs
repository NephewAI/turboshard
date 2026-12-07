//! This module holds the properties of the files of a step.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;

use bolero::check;

use super::StepFiles;

#[test]
fn every_step_gets_its_own_directory_that_only_its_user_can_enter() {
    check!()
        .with_generator(0..8u8)
        .exhaustive()
        .for_each(|count| {
            let temp = tempfile::tempdir()?;
            let runtime =
                tokio::runtime::Builder::new_current_thread().build()?;
            let (mut dirs, mut kept) = (BTreeSet::new(), Vec::new());
            for _ in 0..=*count {
                let files = runtime
                    .block_on(StepFiles::create_in_temp(
                        &temp.path().join("run"),
                    ))
                    .map_err(std::io::Error::other)?;
                let mode =
                    std::fs::metadata(files.dir.path())?.permissions().mode();
                assert_eq!(mode & 0o777, 0o700);
                assert!(dirs.insert(files.dir.path().to_path_buf()));
                kept.push(files);
            }
            Ok::<_, std::io::Error>(())
        });
}
