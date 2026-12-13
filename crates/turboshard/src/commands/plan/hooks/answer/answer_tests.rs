//! Properties of what the hooks' outputs decide.

use std::collections::BTreeMap;

use bolero::{TypeGenerator, check};
use turboshard_plan::RunId;
use turboshard_setups::protocol::{ActionOutput, EntryName, StopOutput};

use super::{DeferTarget, HookAnswer, HookVerdict};
use crate::commands::plan::hooks::error::HookError;
use crate::commands::plan::hooks::plan_stop::PlanStop;

/// What a hook writes for `defer-to`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum DeferText {
    /// A run id.
    Run(u64),
    /// Text that is no run id.
    Soon,
}

/// The decision keys that the hooks wrote, the other outputs, and the run of
/// the `defer-to` input.
#[derive(Debug, Clone, TypeGenerator)]
struct Written {
    fail: Option<String>,
    skip: Option<String>,
    defer: Option<String>,
    defer_to: Option<DeferText>,
    other: BTreeMap<EntryName, String>,
    input: Option<u64>,
    shout: bool,
}

/// What the rules say the hooks' outputs decide.
#[derive(Debug)]
enum Expected {
    Failed(String),
    NotARunId,
    Conflict,
    Answer(HookVerdict, DeferTarget),
}

/// Keeps a decision that is set and not empty.
fn set_text(text: Option<&String>) -> Option<&String> {
    text.filter(|text| !text.is_empty())
}

impl Written {
    /// Returns the outputs as the hooks left them.
    fn outputs(&self) -> BTreeMap<EntryName, String> {
        let defer_to = self.defer_to.map(|text| match text {
            DeferText::Run(run) => run.to_string(),
            DeferText::Soon => String::from("soon"),
        });
        let decisions = [
            ("fail", self.fail.clone()),
            ("skip", self.skip.clone()),
            ("defer", self.defer.clone()),
            ("defer-to", defer_to),
        ];
        let mut outputs = self.other.clone();
        for (key, value) in decisions {
            let key = if self.shout {
                key.to_uppercase()
            } else {
                key.to_owned()
            };
            outputs.extend(
                value.map(|value| (EntryName::from(key.as_str()), value)),
            );
        }
        outputs
    }

    /// States what the rules decide: `fail` first, then a `defer-to` that is
    /// no run or differs from the input's, then `skip` over `defer`.
    fn expected(&self) -> Expected {
        let (hook, input) = (self.hook_run(), self.input.map(RunId));
        if let Some(reason) = set_text(self.fail.as_ref()) {
            Expected::Failed(reason.clone())
        } else if matches!(self.defer_to, Some(DeferText::Soon)) {
            Expected::NotARunId
        } else if hook.zip(input).is_some_and(|(hook, input)| hook != input) {
            Expected::Conflict
        } else {
            let target = match (hook, input) {
                (Some(run), _) => DeferTarget::Hook(run),
                (None, Some(run)) => DeferTarget::Input(run),
                (None, None) => DeferTarget::Nobody,
            };
            Expected::Answer(self.verdict(), target)
        }
    }

    /// Gives the run that the hooks wrote for `defer-to`, if it is one.
    fn hook_run(&self) -> Option<RunId> {
        match self.defer_to {
            Some(DeferText::Run(run)) => Some(RunId(run)),
            Some(DeferText::Soon) | None => None,
        }
    }

    /// Gives what `skip` and then `defer` decide.
    fn verdict(&self) -> HookVerdict {
        let stop = set_text(self.skip.as_ref())
            .map(|reason| PlanStop::Skip(reason.clone()))
            .or_else(|| {
                set_text(self.defer.as_ref())
                    .map(|reason| PlanStop::Defer(reason.clone()))
            });
        stop.map_or(HookVerdict::Proceed, HookVerdict::Stop)
    }
}

#[test]
fn the_outputs_decide_by_fail_then_skip_then_defer_and_the_rest_pass_through() {
    check!().with_type::<Written>().for_each(|written| {
        let input = written.input.map(RunId);
        let answer = HookAnswer::read_outputs(written.outputs(), input);
        match (written.expected(), answer) {
            (Expected::Failed(said), Err(HookError::Failed(got))) => {
                assert_eq!(said, got);
            }
            (Expected::NotARunId, Err(HookError::NotARunId(_)))
            | (Expected::Conflict, Err(HookError::Conflict { .. })) => {}
            (Expected::Answer(verdict, target), Ok(answer)) => {
                assert_eq!(answer.verdict, verdict);
                assert_eq!(answer.defer_to, target);
                assert_eq!(answer.passed, written.other);
            }
            (expected, got) => panic!("{expected:?} but {got:?}"),
        }
    });
}

/// An output of the plan, written in its own case or in capitals, among others.
#[derive(Debug, Clone, TypeGenerator)]
struct Clash {
    output: ActionOutput,
    stop: StopOutput,
    stopped: bool,
    upper: bool,
    other: BTreeMap<EntryName, String>,
}

#[test]
fn an_output_named_like_one_of_the_plans_is_refused_in_any_case() {
    check!().with_type::<Clash>().for_each(|clash| {
        let name = if clash.stopped {
            clash.stop.output_name()
        } else {
            clash.output.output_name()
        };
        let name = if clash.upper {
            name.to_uppercase()
        } else {
            name.to_owned()
        };
        let mut outputs = clash.other.clone();
        outputs.insert(EntryName::from(name), String::from("x"));
        let answer = HookAnswer::read_outputs(outputs, None);
        assert!(matches!(answer, Err(HookError::Reserved(_))), "{answer:?}");
    });
}
