//! The property that a step is exactly one of `uses` and `run` and accepts only
//! that kind's keys.

use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::{ControlAction, SetupStep, StepId, WaitAllMarker, WaitedIds};

/// A key of a `wait`, `wait-all`, `cancel` or `run` step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum ControlKey {
    Wait,
    WaitAll,
    Cancel,
    Run,
    Naming,
    Background,
    Condition,
    ContinueOnError,
    Timeout,
}

impl ControlKey {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Wait => "wait: a",
            Self::WaitAll => "wait-all:",
            Self::Cancel => "cancel: a",
            Self::Run => "run: x",
            Self::Naming => "id: b\nname: n",
            Self::Background => "background: true",
            Self::Condition => "if: always()",
            Self::ContinueOnError => "continue-on-error: true",
            Self::Timeout => "timeout-minutes: 3",
        }
    }
}

fn control_action(step: &SetupStep) -> Option<&ControlAction> {
    match step {
        SetupStep::Control(control) => Some(&control.action),
        SetupStep::Work(_) | SetupStep::Parallel(_) => None,
    }
}

#[test]
fn a_control_step_has_one_control_key_and_only_an_id_and_a_name() {
    let generated = check!().with_type::<BTreeSet<ControlKey>>();
    generated.for_each(|keys| {
        let yaml: Vec<_> = keys.iter().map(|key| key.expected_line()).collect();
        let parsed = serde_saphyr::from_str::<SetupStep>(&yaml.join("\n"));
        let controls =
            [ControlKey::Wait, ControlKey::WaitAll, ControlKey::Cancel]
                .into_iter()
                .filter(|key| keys.contains(key))
                .count();
        let run = keys.contains(&ControlKey::Run);
        let strays = keys.contains(&ControlKey::Background)
            || keys.contains(&ControlKey::Condition)
            || keys.contains(&ControlKey::Timeout);
        let valid = if controls == 0 {
            run
        } else {
            controls == 1 && !run && !strays
        };
        assert_eq!(parsed.is_ok(), valid, "{yaml:?}");
        let is_control = matches!(parsed.as_ref(), Ok(SetupStep::Control(_)));
        assert_eq!(is_control, valid && controls == 1);
    });
}

#[test]
fn wait_takes_one_id_or_a_list_and_serializes_as_a_list() {
    check!().with_type::<Vec<StepId>>().for_each(|ids| {
        let names: Vec<_> = ids.iter().map(|id| id.0.as_str()).collect();
        let listed = format!("wait: [{}]", names.join(", "));
        let step: SetupStep = serde_saphyr::from_str(&listed).unwrap();
        let wanted = ControlAction::Wait {
            wait: WaitedIds(ids.clone()),
        };
        assert_eq!(control_action(&step), Some(&wanted));
        if let [one] = ids.as_slice() {
            let scalar = format!("wait: {}", one.0);
            let same: SetupStep = serde_saphyr::from_str(&scalar).unwrap();
            assert_eq!(control_action(&same), Some(&wanted));
        }
        let written = serde_json::to_value(&step).unwrap();
        assert_eq!(written["wait"], serde_json::json!(names));
    });
}

#[test]
fn wait_all_takes_no_value_or_a_boolean_and_serializes_as_true() {
    check!().with_type::<Option<bool>>().for_each(|value| {
        let text = match value {
            Some(flag) => format!("wait-all: {flag}"),
            None => String::from("wait-all:"),
        };
        let step: SetupStep = serde_saphyr::from_str(&text).unwrap();
        let wanted = ControlAction::WaitAll {
            wait_all: WaitAllMarker,
        };
        assert_eq!(control_action(&step), Some(&wanted));
        let written = serde_json::to_value(&step).unwrap();
        assert_eq!(written["wait-all"], serde_json::json!(true));
    });
}

/// The kind of a step inside a `parallel` list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum GroupItem {
    Run,
    Uses,
    Wait,
    Cancel,
    Parallel,
}

impl GroupItem {
    fn expected_item(self) -> &'static str {
        match self {
            Self::Run => "  - run: x",
            Self::Uses => "  - uses: $/a",
            Self::Wait => "  - wait: a",
            Self::Cancel => "  - cancel: a",
            Self::Parallel => "  - parallel: [{ run: x }]",
        }
    }
}

#[test]
fn a_parallel_step_lists_only_run_and_uses_steps_and_takes_no_other_key() {
    let generated = check!().with_type::<(Vec<GroupItem>, bool)>();
    generated.for_each(|(items, with_name)| {
        let mut lines = vec!["parallel:"];
        lines.extend(items.iter().map(|item| item.expected_item()));
        if *with_name {
            lines.push("name: n");
        }
        let parsed = serde_saphyr::from_str::<SetupStep>(&lines.join("\n"));
        let work_only = items
            .iter()
            .all(|item| matches!(item, GroupItem::Run | GroupItem::Uses));
        let valid = !items.is_empty() && work_only && !with_name;
        assert_eq!(parsed.is_ok(), valid, "{lines:?}");
        let is_group = matches!(parsed, Ok(SetupStep::Parallel(_)));
        assert_eq!(is_group, valid);
    });
}

/// A key that decides what kind of step the file writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum StepKey {
    Uses,
    With,
    Run,
    Shell,
}

impl StepKey {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Uses => "uses: $/a",
            Self::With => "with: { a: b }",
            Self::Run => "run: x",
            Self::Shell => "shell: bash",
        }
    }
}

#[test]
fn a_step_is_exactly_one_of_uses_and_run_with_only_its_own_keys() {
    check!().with_type::<BTreeSet<StepKey>>().for_each(|keys| {
        let yaml: Vec<_> = keys.iter().map(|key| key.expected_line()).collect();
        let parsed = serde_saphyr::from_str::<SetupStep>(&yaml.join("\n"));
        let uses = keys.contains(&StepKey::Uses);
        let run = keys.contains(&StepKey::Run);
        let strays = (uses && keys.contains(&StepKey::Shell))
            || (run && keys.contains(&StepKey::With));
        assert_eq!(parsed.is_ok(), uses != run && !strays, "{yaml:?}");
        if let Err(error) = parsed {
            let said = error.to_string();
            assert!(
                keys.is_empty()
                    || said.contains("`uses`")
                    || said.contains("`run`")
            );
        }
    });
}

#[test]
fn a_steps_id_is_its_work_or_control_id_and_a_group_has_none() {
    check!().with_type::<SetupStep>().for_each(|step| {
        let expected = match step {
            SetupStep::Work(work) => work.id.as_ref(),
            SetupStep::Control(control) => control.id.as_ref(),
            SetupStep::Parallel(_) => None,
        };
        assert_eq!(step.step_id(), expected);
    });
}
