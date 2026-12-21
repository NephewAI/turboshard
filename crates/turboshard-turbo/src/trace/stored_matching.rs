//! Matching stored traces, decoding each only when it is judged.

use std::ops::ControlFlow;

use super::format::Trace;
use super::head::HeadView;
use super::matching::{MatchContext, TraceMatcher};
use super::miss::{MissKind, TraceMiss};
use super::stored::StoredTrace;

impl<Head: HeadView> TraceMatcher<'_, Head> {
    /// # Pick Holding Trace
    ///
    /// Judges `candidates`, newest first, and gives the first that holds, or
    /// else the newest one's miss, or no candidate when none decodes. A
    /// candidate is decoded when it is judged, and one that does not decode is
    /// skipped.
    pub fn pick_holding(
        &self,
        candidates: &[StoredTrace],
        context: &MatchContext<'_>,
    ) -> Result<Trace, TraceMiss> {
        let judged = candidates
            .iter()
            .filter_map(|stored| {
                stored
                    .decode_stored()
                    .inspect_err(|error| {
                        tracing::warn!(
                            "a stored trace is undecodable: {error}"
                        );
                    })
                    .ok()
            })
            .try_fold(None, |first_miss, trace| {
                match self.check_trace(&trace, context) {
                    Ok(()) => ControlFlow::Break(trace),
                    Err(miss) => {
                        ControlFlow::Continue(first_miss.or(Some(miss)))
                    }
                }
            });
        match judged {
            ControlFlow::Break(trace) => Ok(trace),
            ControlFlow::Continue(miss) => Err(miss.unwrap_or_else(|| {
                TraceMiss::without_detail(MissKind::NoCandidate)
            })),
        }
    }
}
