//! The problems found so far.

use turboshard_plan::CapName;

use super::error::{CheckError, CheckErrors};
use super::place::Place;
use super::problem::Problem;
use crate::actions::setups::order::{Cycle, Waits};

/// The problems found so far.
#[derive(Default)]
pub(super) struct Findings(Vec<CheckError>);

impl Findings {
    /// Records a problem at a place.
    pub(super) fn report(&mut self, at: &Place, problem: Problem) {
        self.0.push(CheckError {
            capability: at.capability.clone(),
            step: at.step.clone(),
            problem,
        });
    }

    /// Records every problem of a scan at a place.
    pub(super) fn report_all(&mut self, at: &Place, problems: Vec<Problem>) {
        for problem in problems {
            self.report(at, problem);
        }
    }

    /// The order, or the errors found, cycles included.
    pub(super) fn conclude(
        mut self,
        waits: &Waits,
    ) -> Result<Vec<CapName>, CheckErrors> {
        let order = Cycle::order(waits);
        if let Err(cycle) = &order
            && let Some(first) = cycle.0.first()
        {
            let at = Place::setup(first.clone());
            self.report(
                &at,
                Problem::Cycle {
                    path: cycle.0.clone(),
                },
            );
        }
        match order {
            Ok(order) if self.0.is_empty() => Ok(order),
            _ => Err(CheckErrors(self.0)),
        }
    }
}
