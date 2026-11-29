//! Properties of the protocol over the runner's real files.

mod support;

use bolero::check;

use self::support::Layout;
use super::{ActionOutput, EntryFile, Protocol, ProtocolError};

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// The protocol failed.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// A file couldn't be made.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[test]
fn the_live_protocol_appends_to_the_runners_files_and_needs_all_three() {
    check!()
        .with_type::<Layout>()
        .with_iterations(16)
        .for_each(|layout| {
            let directory = tempfile::tempdir()?;
            let paths = layout.paths(directory.path());
            let live = Protocol::live(
                paths.output.as_deref(),
                paths.summary.as_deref(),
                paths.path.as_deref(),
            );
            let Some(missing) = layout.missing() else {
                let mut live = live?;
                live.set_output(ActionOutput::Bin, &String::from("/bin/x"))?;
                live.set_output(ActionOutput::Tasks, &String::from("3"))?;
                let written =
                    std::fs::read_to_string(directory.path().join("output"))?;
                assert_eq!(written.parse::<EntryFile>()?.entries().len(), 2);
                return Ok::<(), CaseError>(());
            };
            assert!(live.as_ref().is_err_and(|error| {
                error.to_string().starts_with(&missing.to_string())
            }));
            assert!(matches!(
                live,
                Err(ProtocolError::NoFile { file }) if file == missing
            ));
            Ok(())
        });
}
