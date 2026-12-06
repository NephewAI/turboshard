//! Properties of pools.

use std::cmp::Ordering;

use bolero::check;

use crate::names::{Label, Rendered};

use super::*;

#[test]
fn a_runs_on_serializes_back_to_itself() {
    check!().with_type::<RunsOn>().for_each(|runs_on| {
        let json = serde_json::to_string(runs_on).unwrap_or_default();
        let back = serde_json::from_str::<RunsOn>(&json);
        let again = back.and_then(|back| serde_json::to_string(&back));
        assert_eq!(again.ok(), Some(json));
    });
}

#[test]
fn pools_order_by_priority_then_cost() {
    check!().with_type::<(RunnerPool, RunnerPool)>().for_each(
        |(first, second)| {
            let want = second
                .priority
                .cmp(&first.priority)
                .then(first.cost.0.total_cmp(&second.cost.0));
            assert_eq!(first.compare_precedence(second), want);
            assert_eq!(
                first.compare_precedence(second),
                second.compare_precedence(first).reverse()
            );
            assert_eq!(first.compare_precedence(first), Ordering::Equal);
        },
    );
}

#[test]
fn priority_and_cost_read_plain_numbers_and_a_full_on_full_reads_its_name() {
    check!().with_type::<(PoolPriority, OnFull)>().for_each(
        |(priority, on_full)| {
            let json = serde_json::to_string(priority).unwrap_or_default();
            assert_eq!(
                serde_json::from_str::<PoolPriority>(&json).ok().as_ref(),
                Some(priority)
            );
            let json = serde_json::to_string(on_full).unwrap_or_default();
            assert_eq!(
                serde_json::from_str::<OnFull>(&json).ok().as_ref(),
                Some(on_full)
            );
        },
    );
}

#[test]
fn a_runner_reads_as_its_label_its_labels_or_its_group_and_labels() {
    let cases = (produce::<(Label, Vec<Label>)>(), 0..3_u8);
    check!()
        .with_generator(cases)
        .for_each(|((one, many), kind)| {
            let list: Vec<String> =
                many.iter().map(ToString::to_string).collect();
            let (runs_on, wanted) = match kind {
                0 => (
                    RenderedRunsOn::Label(Rendered::from(one.to_string())),
                    one.to_string(),
                ),
                1 => (RenderedRunsOn::Labels(many.clone()), list.join(", ")),
                _ => (
                    RenderedRunsOn::Group {
                        group: one.clone(),
                        labels: many.clone(),
                    },
                    format!("{one}: {}", list.join(", ")),
                ),
            };
            assert_eq!(runs_on.to_string(), wanted);
        });
}
