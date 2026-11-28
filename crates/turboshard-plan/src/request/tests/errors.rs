//! Properties of the errors a request can fail with.

use bolero::check;

use super::*;

#[test]
fn a_bad_name_fails_with_a_config_error() {
    check!()
        .with_type::<(PlanRequest, TaskKey, Task, CapName, PoolName)>()
        .for_each(|(request, id, task, cap, pool)| {
            let mut request = request.clone().repaired();
            let known = request.capabilities.kind(cap).is_some();
            let pooled = request.pools.iter().any(|each| each.name == *pool);
            let tags = vec![Tag::Needs(cap.clone()), Tag::Pool(pool.clone())];
            request.tasks.insert(
                id.clone(),
                Task {
                    tags,
                    package_tags: Vec::new(),
                    deps: Vec::new(),
                    ..task.clone()
                },
            );
            let error = request.plan().err().map(|error| error.kind());
            assert!(known && pooled || error == Some(ErrorKind::Config));
        });
}

#[test]
fn a_cap_below_a_groups_classes_fails_as_a_routing_error() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, _)) = request.solved() else {
            return;
        };
        let tight = PlanRequest {
            max: Some(Max::MIN),
            ..request
        };
        match tight.plan() {
            Err(error) => assert_eq!(error.kind(), ErrorKind::Routing),
            Ok(plan) => {
                assert!(plan.runners_per_group().values().all(|c| c.0 <= 1));
            }
        }
    });
}

#[test]
fn an_overlay_naming_nothing_or_setting_what_the_task_keeps_out_fails() {
    check!()
        .with_type::<(PlanRequest, TaskKey, Task, OverlayName)>()
        .for_each(|(request, id, task, overlay)| {
            let request =
                request.clone().repaired().tagged_env(id, task, overlay);
            let missing = request.plan().err();
            assert!(matches!(missing, Some(PlanError::UnknownOverlay { .. })));
            let setting =
                request.with_overlay(overlay, Overlay::setting_z(Vec::new()));
            let outside = setting.plan().err();
            assert!(matches!(
                outside,
                Some(PlanError::OverlayOutsidePassThrough { .. })
            ));
            let excepting = Overlay::setting_z(vec![id.clone()]);
            let excepted = request.with_overlay(overlay, excepting).plan();
            let blamed = match excepted {
                Err(PlanError::OverlayOutsidePassThrough { task, .. }) => {
                    Some(task)
                }
                _ => None,
            };
            assert!(blamed.is_none_or(|blamed| blamed != *id));
        });
}

#[test]
fn a_dependency_the_graph_lacks_fails_as_an_internal_error() {
    check!()
        .with_type::<(PlanRequest, TaskKey, Task, TaskKey)>()
        .for_each(|(request, id, task, missing)| {
            let mut request = request.clone().repaired();
            request.tasks.remove(missing);
            request.tasks.values_mut().for_each(|other| {
                other.deps.retain(|dep| dep != missing);
            });
            let task = Task {
                deps: vec![missing.clone()],
                ..task.clone()
            };
            request.tasks.insert(id.clone(), task);
            let error = request.plan().err();
            let wanted = id != missing;
            let blamed = matches!(
                &error,
                Some(PlanError::UnknownDependency { task, dependency })
                    if task == id && dependency == missing
            );
            assert_eq!(blamed, wanted);
        });
}
