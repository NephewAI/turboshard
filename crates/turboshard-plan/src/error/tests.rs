//! Properties of the planner's errors.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::names::{InputText, ReasonText, TemplateVariable};

/// An error and a name its message holds.
type Case = (PlanError, String);

/// The names an error can carry.
#[derive(Debug, TypeGenerator)]
struct Names {
    cap: CapName,
    pool: PoolName,
    overlay: OverlayName,
    var: EnvVar,
    task: TaskKey,
    group: JobGroup,
    max: Max,
    classes: ClassCount,
    count: TaskCount,
    fix: ReasonText,
    known: List<CapName>,
}

impl Names {
    /// The errors a config mistake gives, each with a name its message holds.
    fn config(&self) -> Vec<Case> {
        let task = self.task.clone();
        let pools = List(vec![self.pool.clone()]);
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
    fn routing(&self) -> Vec<Case> {
        let unserved = Unserved {
            task: self.task.clone(),
            needs: self.known.clone(),
        };
        let none = PlanError::NoEligiblePool {
            count: self.count,
            tasks: List(vec![unserved]),
            fix: self.fix.clone(),
        };
        let cap = PlanError::CapBelowClasses {
            group: self.group.clone(),
            classes: self.classes,
            max: self.max,
        };
        let pools = List(vec![self.pool.clone()]);
        let full = PlanError::AllFleetsFull {
            group: self.group.clone(),
            pools,
        };
        vec![
            (none, format!("{} needs", self.task)),
            (cap, format!("max is {}", self.max)),
            (full, format!("group `{}`", self.group)),
        ]
    }
}

#[test]
fn a_config_error_names_what_is_wrong_and_exits_as_config() {
    check!().with_type::<Names>().for_each(|names| {
        for (error, named) in names.config() {
            assert_eq!(error.kind(), ErrorKind::Config);
            assert!(error.to_string().contains(&named), "{error}");
        }
    });
}

#[test]
fn a_routing_error_names_what_is_wrong_and_exits_as_routing() {
    check!().with_type::<Names>().for_each(|names| {
        for (error, named) in names.routing() {
            assert_eq!(error.kind(), ErrorKind::Routing);
            assert!(error.to_string().contains(&named), "{error}");
        }
    });
}

#[test]
fn a_template_error_is_a_config_error_and_keeps_its_message() {
    check!()
        .with_type::<(InputText, TemplateVariable)>()
        .for_each(|(template, name)| {
            let inner = TemplateError::Unknown {
                template: template.clone(),
                name: name.clone(),
            };
            let error = PlanError::from(inner.clone());
            assert_eq!(error.kind(), ErrorKind::Config);
            assert_eq!(error.to_string(), inner.to_string());
        });
}

#[test]
fn a_json_failure_is_an_internal_error() {
    check!().with_type::<String>().for_each(|text| {
        let Err(failure) = serde_json::from_str::<u8>(text) else {
            return;
        };
        let error = PlanError::from(failure);
        assert_eq!(error.kind(), ErrorKind::Internal);
        let start = "couldn't write the plan as JSON";
        assert!(error.to_string().starts_with(start));
    });
}

#[test]
fn a_list_prints_its_items_joined_by_commas() {
    check!().with_type::<List<CapName>>().for_each(|list| {
        let items: Vec<String> =
            list.0.iter().map(ToString::to_string).collect();
        assert_eq!(list.to_string(), items.join(", "));
    });
}
