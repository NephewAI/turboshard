//! Properties of the planner's errors.

mod support;

use bolero::check;

use super::*;
use crate::names::{InputText, TemplateVariable};
use support::ErrorNames;

#[test]
fn a_config_error_names_what_is_wrong_and_exits_as_config() {
    check!().with_type::<ErrorNames>().for_each(|names| {
        names.config_cases().into_iter().for_each(|(error, named)| {
            assert_eq!(error.error_kind(), ErrorKind::Config);
            assert!(error.to_string().contains(&named), "{error}");
        });
    });
}

#[test]
fn a_routing_error_names_what_is_wrong_and_exits_as_routing() {
    check!().with_type::<ErrorNames>().for_each(|names| {
        names
            .routing_cases()
            .into_iter()
            .for_each(|(error, named)| {
                assert_eq!(error.error_kind(), ErrorKind::Routing);
                assert!(error.to_string().contains(&named), "{error}");
            });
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
            assert_eq!(error.error_kind(), ErrorKind::Config);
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
        assert_eq!(error.error_kind(), ErrorKind::Internal);
        let start = "couldn't write the plan as JSON";
        assert!(error.to_string().starts_with(start));
    });
}

#[test]
fn a_list_prints_its_items_joined_by_commas() {
    check!().with_type::<CommaList<CapName>>().for_each(|list| {
        let items: Vec<String> =
            list.0.iter().map(ToString::to_string).collect();
        assert_eq!(list.to_string(), items.join(", "));
    });
}

#[test]
fn a_missing_dependency_is_an_internal_error_naming_both_tasks() {
    check!()
        .with_type::<(TaskKey, TaskKey)>()
        .for_each(|(task, dep)| {
            let error = PlanError::UnknownDependency {
                task: task.clone(),
                dependency: dep.clone(),
            };
            assert_eq!(error.error_kind(), ErrorKind::Internal);
            let text = error.to_string();
            assert!(text.contains(&task.to_string()), "{error}");
            assert!(text.contains(&dep.to_string()), "{error}");
        });
}
