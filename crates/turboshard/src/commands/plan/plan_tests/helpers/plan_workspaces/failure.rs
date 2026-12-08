//! Test code that separates the plan's own failure from the harness's failure.

use crate::lib_tests::helpers::shared_mocks::CaptureBuffer;
pub(crate) use crate::lib_tests::helpers::shared_mocks::CaseError as Failure;
use crate::logging::LoggingSetup;
use tracing_subscriber::filter::LevelFilter;
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

/// The failure of a plan: its report and the error annotations it raised on
/// the run.
#[derive(Debug)]
pub(crate) struct PlanFailure {
    /// The report that the command returned.
    pub(crate) report: eyre::Report,
    /// The annotations that the command raised, in order.
    pub(crate) annotations: Vec<RunAnnotation>,
}

impl PlanFailure {
    /// Pairs a report with the annotations that were raised with it.
    pub(crate) const fn new(
        report: eyre::Report,
        annotations: Vec<RunAnnotation>,
    ) -> Self {
        Self {
            report,
            annotations,
        }
    }

    /// Gives the place in a file that the failure points at, if it points at
    /// one: the first annotation that names a file.
    pub(crate) fn find_failure_place(&self) -> Option<&RunAnnotation> {
        self.annotations.iter().find(|each| each.file.is_some())
    }
}

/// Runs `work` and reads the error annotations that it raises, as the run page
/// receives them.
pub(crate) fn capture_annotations<T>(
    work: impl FnOnce() -> T,
) -> (T, Vec<RunAnnotation>) {
    let seen = CaptureBuffer::default();
    let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
        .build_subscriber(seen.clone());
    let done = tracing::subscriber::with_default(subscriber, work);
    let written = seen.written_text();
    let found = written.lines().filter_map(read_error_command).collect();
    (done, found)
}

/// Reads the position properties of an `::error` workflow command line.
fn read_error_command(line: &str) -> Option<RunAnnotation> {
    let header = line.strip_prefix("::error ")?.split("::").next()?;
    let props: Vec<(&str, &str)> = header
        .split(',')
        .filter_map(|prop| prop.split_once('='))
        .collect();
    let find = |key: &str| {
        props
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| *value)
    };
    let number = |key: &str| find(key).and_then(|value| value.parse().ok());
    Some(RunAnnotation {
        file: find("file").map(str::to_owned),
        line: number("line").map(SourceLine),
        col: number("col").map(SourceColumn),
        ..RunAnnotation::new(String::new())
    })
}

/// A plan's own failure inside, and the failure of the harness outside.
pub(crate) type Attempt<T> = Result<Result<T, PlanFailure>, Failure>;
