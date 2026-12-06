//! Properties of the errors a request can fail with.

use bolero::check;

use super::*;
use crate::capability_set::CapabilitySet;
use crate::env_overlay::EnvTemplates;
use crate::names::EnvVar;
use crate::prepared_request::PreparedRequest;
use crate::shard_template::TemplateError;

#[test]
fn a_needs_or_has_name_the_config_lacks_fails_the_prepare_step() {
    check!()
        .with_type::<(CapabilitySet, CapName, bool)>()
        .for_each(|(capabilities, cap, needs)| {
            let kind = if *needs { "needs" } else { "has" };
            let Ok(template) = format!("{{{kind}.{cap}}}").parse() else {
                return;
            };
            let known = capabilities.capability_kind(cap).is_some();
            let request = PlanRequest {
                capabilities: capabilities.clone(),
                env: EnvTemplates::from([(EnvVar::from("X"), template)]),
                ..PlanRequest::default()
            };
            let failed = PreparedRequest::try_from(&request).err();
            let unknown = matches!(
                failed,
                Some(PlanError::Template(
                    TemplateError::UnknownCapability { .. }
                ))
            );
            assert_eq!(known, !unknown);
        });
}

#[test]
fn a_bad_name_fails_the_plan() {
    check!()
        .with_type::<(PlanRequest, CapName, PoolName)>()
        .for_each(|(request, cap, pool)| {
            let request = request.clone().into_repaired();
            let known = request.capabilities.capability_kind(cap).is_some();
            let pooled = request.pools.iter().any(|each| each.name == *pool);
            let tags =
                vec![TaskTag::Needs(cap.clone()), TaskTag::Pool(pool.clone())];
            let tagged = |_: &TaskKey, task| TurboTask {
                tags: tags.clone(),
                package_tags: Vec::new(),
                ..task
            };
            let request = PlanRequest {
                tasks: request.tasks.clone().map_tasks(tagged),
                ..request
            };
            let failed = request.plan_shards().is_err();
            assert!(request.tasks.is_empty() || known && pooled || failed);
        });
}

#[test]
fn a_cap_below_a_groups_classes_fails_the_plan() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, _)) = request.solve_repaired() else {
            return;
        };
        let tight = PlanRequest {
            max: Some(MaxRunners::MIN),
            ..request
        };
        match tight.plan_shards() {
            Err(error) => assert!(error.to_string().starts_with("max is")),
            Ok(plan) => {
                assert!(plan.groups.values().all(|g| g.shards.0 <= 1));
            }
        }
    });
}

#[test]
fn an_overlay_naming_nothing_or_setting_what_the_task_keeps_out_fails() {
    check!().with_type::<(PlanRequest, OverlayName)>().for_each(
        |(request, overlay)| {
            let request = request.clone().into_repaired().tagged_env(overlay);
            let Some((id, _)) = request.tasks.first() else {
                return;
            };
            let missing = request.plan_shards().err();
            assert!(matches!(missing, Some(PlanError::UnknownOverlay { .. })));
            let setting = request
                .with_overlay(overlay, EnvOverlay::setting_z(Vec::new()));
            let outside = setting.plan_shards().err();
            assert!(matches!(
                outside,
                Some(PlanError::OverlayOutsidePassThrough { .. })
            ));
            let excepting = EnvOverlay::setting_z(vec![id.clone()]);
            let excepted =
                request.with_overlay(overlay, excepting).plan_shards();
            let blamed = match excepted {
                Err(PlanError::OverlayOutsidePassThrough { task, .. }) => {
                    Some(task)
                }
                _ => None,
            };
            assert!(blamed.is_none_or(|blamed| blamed != *id));
        },
    );
}
