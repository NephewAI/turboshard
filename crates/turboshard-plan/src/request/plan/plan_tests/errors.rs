//! Property tests for the errors a request can fail with.

use std::collections::BTreeSet;
use std::time::Duration;

use bolero::check;

use super::*;
use crate::names::EnvVar;
use crate::request::overlay::EnvTemplates;
use crate::request::prepared::PreparedRequest;
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::tasks::input::TaskIndex;
use crate::tasks::tag::BeforeTagError;

/// Returns whether the task at `from` is the task at `to` or depends on it,
/// directly or not.
fn can_reach_task(request: &PlanRequest, from: usize, to: usize) -> bool {
    let mut seen = BTreeSet::from([from]);
    let mut todo = vec![from];
    while let Some(at) = todo.pop() {
        let deps = request.tasks.get(at).map(|(_, task)| &task.deps);
        for dep in deps.into_iter().flatten() {
            if seen.insert(dep.0) {
                todo.push(dep.0);
            }
        }
    }
    seen.contains(&to)
}

/// Returns the request with only `from` tagged `before:` the capability and
/// only `to` tagged `needs:` it.
fn mark_before_and_needs(
    request: PlanRequest,
    cap: &CapName,
    from: &TaskKey,
    to: &TaskKey,
) -> PlanRequest {
    let marked = |id: &TaskKey, task| {
        let before = (id == from).then(|| TaskTag::Before(cap.clone()));
        let needs = (id == to).then(|| TaskTag::Needs(cap.clone()));
        TurboTask {
            tags: before.into_iter().chain(needs).collect(),
            package_tags: Vec::new(),
            ..task
        }
    };
    PlanRequest {
        tasks: request.tasks.clone().map_tasks(marked),
        ..request
    }
}

/// Returns whether each task of the chain depends directly on the next.
fn follows_dependencies(request: &PlanRequest, chain: &[TaskKey]) -> bool {
    let position =
        |key: &TaskKey| request.tasks.iter().position(|(each, _)| each == key);
    chain.windows(2).all(|pair| {
        let next = pair.get(1).and_then(position);
        let at = pair.first().and_then(|key| request.tasks.find_task(key));
        at.zip(next).is_some_and(|(task, next)| {
            task.deps.iter().any(|dep| dep.0 == next)
        })
    })
}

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
                Some(PlanError::UnknownTemplateCapability { .. })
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
fn a_before_name_the_config_lacks_fails_the_prepare_step() {
    check!().with_type::<(PlanRequest, CapName)>().for_each(
        |(request, cap)| {
            let request = request.clone().into_repaired();
            let known = request.capabilities.capability_kind(cap).is_some();
            let tags = vec![TaskTag::Before(cap.clone())];
            let tagged = |_: &TaskKey, task| TurboTask {
                tags: tags.clone(),
                package_tags: Vec::new(),
                ..task
            };
            let request = PlanRequest {
                tasks: request.tasks.clone().map_tasks(tagged),
                ..request
            };
            let failed = PreparedRequest::try_from(&request).err();
            let unknown = matches!(
                failed,
                Some(PlanError::BeforeTag(BeforeTagError::Unknown { .. }))
            );
            assert_eq!(request.tasks.is_empty() || known, !unknown);
        },
    );
}

#[test]
fn a_before_tag_on_a_before_tasks_setup_fails_the_prepare_step() {
    check!().with_type::<(PlanRequest, CapName)>().for_each(
        |(request, cap)| {
            let mut request = request.clone().into_repaired();
            let kind = CapabilityKind::Setup(Duration::ZERO);
            request.capabilities.defined.insert(cap.clone(), kind);
            request.capabilities.before_tasks.insert(cap.clone());
            let tags = vec![TaskTag::Before(cap.clone())];
            let tagged = |_: &TaskKey, task| TurboTask {
                tags: tags.clone(),
                package_tags: Vec::new(),
                ..task
            };
            let request = PlanRequest {
                tasks: request.tasks.clone().map_tasks(tagged),
                ..request
            };
            let failed = PreparedRequest::try_from(&request).err();
            assert_eq!(
                request.tasks.is_empty(),
                !matches!(
                    failed,
                    Some(PlanError::BeforeTag(
                        BeforeTagError::OnBeforeTasksSetup { .. }
                    ))
                )
            );
        },
    );
}

#[test]
fn a_task_tagged_before_a_setup_that_it_waits_for_fails_with_the_chain() {
    check!()
        .with_type::<(PlanRequest, CapName, TaskIndex, TaskIndex)>()
        .for_each(|(request, cap, tagged, needing)| {
            let mut request = request.clone().into_repaired();
            request.capabilities.before_tasks.clear();
            let kind = CapabilityKind::Setup(Duration::ZERO);
            request.capabilities.defined.insert(cap.clone(), kind);
            let (Some((from, _)), Some((to, _))) =
                (request.tasks.get(tagged.0), request.tasks.get(needing.0))
            else {
                return;
            };
            let (from, to) = (from.clone(), to.clone());
            let reachable = can_reach_task(&request, tagged.0, needing.0);
            let request = mark_before_and_needs(request, cap, &from, &to);
            match PreparedRequest::try_from(&request).err() {
                Some(PlanError::BeforeTag(BeforeTagError::Deadlock {
                    task,
                    capability,
                    chain,
                })) => {
                    assert!(reachable);
                    assert_eq!((&task, &capability), (&from, cap));
                    assert_eq!(chain.first(), Some(&from));
                    assert_eq!(chain.last(), Some(&to));
                    assert!(follows_dependencies(&request, &chain));
                }
                _ => assert!(!reachable),
            }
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
