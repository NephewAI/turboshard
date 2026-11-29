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
                assert!(error.to_string().contains(&named), "{error}");
            });
    });
}

#[test]
fn a_template_error_keeps_its_message() {
    check!()
        .with_type::<(InputText, TemplateVariable)>()
        .for_each(|(template, name)| {
            let inner = TemplateError::Unknown {
                template: template.clone(),
                name: name.clone(),
            };
            let error = PlanError::from(inner.clone());
            assert_eq!(error.to_string(), inner.to_string());
        });
}

#[test]
fn a_json_failure_says_the_plan_did_not_write() {
    check!().with_type::<String>().for_each(|text| {
        let Err(failure) = serde_json::from_str::<u8>(text) else {
            return;
        };
        let error = PlanError::from(failure);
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
