//! Test code that separates the plan's own failure from the harness's failure.

pub(crate) use crate::tests::support::CaseError as Failure;
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

/// Gives the place in a file that the failure points at, if it points at one:
/// the first snippet header.
pub(crate) fn find_failure_place(
    failure: &eyre::Report,
) -> Option<RunAnnotation> {
    let colored = failure.to_string();
    let mut pieces = colored.split('\u{1b}');
    let first = pieces.next().unwrap_or_default();
    let rest = pieces.filter_map(|piece| piece.split_once('m').map(|p| p.1));
    let text = std::iter::once(first).chain(rest).collect::<String>();
    let header = text.split("╭─[").nth(1)?.split(']').next()?;
    let mut parts = header.rsplitn(3, ':');
    let col = parts.next()?.trim().parse::<u32>().ok()?;
    let line = parts.next()?.trim().parse::<u32>().ok()?;
    Some(RunAnnotation {
        file: parts.next().map(str::to_owned),
        line: Some(SourceLine(line)),
        col: Some(SourceColumn(col)),
        ..RunAnnotation::new(String::new())
    })
}

/// A plan's own failure inside, and the failure of the harness outside.
pub(crate) type Attempt<T> = Result<Result<T, eyre::Report>, Failure>;
