//! This module holds the properties of the protocol over the runner's real
//! files.

pub(in crate::protocol) mod helpers;

use bolero::check;

use self::helpers::RunnerLayout;
use super::{ActionOutput, EntryFile, RunnerProtocol};
use crate::SetupError;

/// Why the setup of a property went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// The protocol failed.
    #[error(transparent)]
    RunnerProtocol(#[from] SetupError),
    /// A file could not be made.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[test]
fn the_live_protocol_appends_to_the_runners_files_and_needs_all_three() {
    check!()
        .with_type::<RunnerLayout>()
        .with_iterations(16)
        .for_each(|layout| {
            let directory = tempfile::tempdir()?;
            let paths = layout.locate_files(directory.path());
            let live = RunnerProtocol::open_live(
                paths.output.as_deref(),
                paths.summary.as_deref(),
                paths.path.as_deref(),
            );
            let Some((missing, name)) = layout.missing_file() else {
                let mut live = live?;
                live.set_output(ActionOutput::Bin, &String::from("/bin/x"))?;
                live.set_output(ActionOutput::Tasks, &String::from("3"))?;
                let written =
                    std::fs::read_to_string(directory.path().join("output"))?;
                let entries = written.parse::<EntryFile>()?;
                assert_eq!(entries.file_entries().len(), 2);
                return Ok::<(), CaseError>(());
            };
            assert!(matches!(
                &live,
                Err(e @ SetupError::NoFile { file })
                    if *file == missing && e.to_string().starts_with(name)
            ));
            Ok(())
        });
}

#[test]
fn every_output_of_the_action_is_in_the_list_of_them() {
    check!()
        .with_type::<ActionOutput>()
        .exhaustive()
        .for_each(|output| assert!(ActionOutput::ALL.contains(output)));
}

#[test]
fn every_stop_output_is_in_the_list_of_them() {
    check!()
        .with_type::<super::StopOutput>()
        .exhaustive()
        .for_each(|output| assert!(super::StopOutput::ALL.contains(output)));
}

#[test]
fn every_output_has_its_own_name() {
    check!()
        .with_type::<(ActionOutput, super::StopOutput)>()
        .exhaustive()
        .for_each(|(output, stop)| {
            assert_ne!(output.output_name(), stop.output_name());
            let named = ActionOutput::ALL
                .iter()
                .filter(|each| each.output_name() == output.output_name());
            assert_eq!(named.count(), 1);
        });
}
