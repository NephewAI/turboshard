//! The names an error can carry, and the errors they build.

use bolero_generator::TypeGenerator;

use crate::max_runners::MaxRunners;
use crate::names::{
    CapName, EnvVar, JobGroup, OverlayName, PoolName, ReasonText,
};
use crate::plan_error::*;
use crate::shard_plan::ReportCount;
use crate::task::TaskKey;

/// An error and a name its message holds.
type ErrorCase = (PlanError, String);

/// The names an error can carry.
#[derive(Debug, TypeGenerator)]
pub(super) struct ErrorNames {
    cap: CapName,
    pool: PoolName,
    overlay: OverlayName,
    var: EnvVar,
    task: TaskKey,
    group: JobGroup,
    max: MaxRunners,
    classes: ReportCount,
    count: ReportCount,
    fix: ReasonText,
    known: CommaList<CapName>,
}

impl ErrorNames {
    /// The errors a config mistake gives, each with a name its message holds.
    pub(super) fn config_cases(&self) -> Vec<ErrorCase> {
        let task = self.task.clone();
        let pools = CommaList(vec![self.pool.clone()]);
        let capability = PlanError::UnknownCapability {
            name: self.cap.clone(),
            task: task.clone(),
            known: self.known.clone(),
        };
        let pool = PlanError::UnknownPool {
            name: self.pool.clone(),
            task: task.clone(),
            pools,
        };
        let overlay = PlanError::UnknownOverlay {
            name: self.overlay.clone(),
            task: task.clone(),
        };
        let outside = PlanError::OverlayOutsidePassThrough {
            overlay: self.overlay.clone(),
            variable: self.var.clone(),
            task,
        };
        vec![
            (capability, format!("needs:{}", self.cap)),
            (pool, format!("pool:{}", self.pool)),
            (overlay, format!("env:{}", self.overlay)),
            (outside, self.var.to_string()),
        ]
    }

    /// The errors that stop routing, each with a name its message holds.
    pub(super) fn routing_cases(&self) -> Vec<ErrorCase> {
        let none = || PlanError::NoEligiblePool {
            count: self.count,
            tasks: CommaList(vec![UnservedTask {
                task: self.task.clone(),
                needs: self.known.clone(),
            }]),
            fix: self.fix.clone(),
        };
        let cap = || PlanError::CapBelowClasses {
            group: self.group.clone(),
            classes: self.classes,
            max: self.max,
        };
        let pools = CommaList(vec![self.pool.clone()]);
        let full = PlanError::AllFleetsFull {
            group: self.group.clone(),
            pools,
        };
        vec![
            (none(), format!("{} needs", self.task)),
            (none(), format!("{} task(s)", self.count.0)),
            (cap(), format!("max is {}", self.max)),
            (cap(), format!("the {} classes", self.classes.0)),
            (full, format!("group `{}`", self.group)),
        ]
    }
}
