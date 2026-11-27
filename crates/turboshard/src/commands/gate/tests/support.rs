//! Shared by the gate's properties.

use bolero_generator::TypeGenerator;

use crate::actions::protocol::Message;
use crate::commands::gate::{GateInputs, JobResult, JobResults};
use crate::environment::{InputName, InputValue, Inputs, JsonInput};

/// A gate's inputs, before they are built.
#[derive(Debug, Clone, TypeGenerator)]
pub struct Case {
    /// The `fail` input.
    pub fail: Option<Message>,
    /// The `pass` input.
    pub pass: Option<Message>,
    /// How each non-plan job ended.
    pub others: Vec<JobResult>,
    /// How the plan job ended.
    pub plan: JobResult,
}

impl Case {
    /// Every job's result, plan included.
    pub fn all(&self) -> JobResults {
        JobResults(self.others.iter().copied().chain([self.plan]).collect())
    }

    /// The inputs these cases make.
    pub fn inputs(&self) -> GateInputs {
        GateInputs {
            results: Some(JsonInput(self.all())),
            plan_result: Some(self.plan),
            pass: self.pass.clone(),
            fail: self.fail.clone(),
        }
    }

    /// The inputs as the runner sets them, every one a string.
    pub fn variables(&self) -> Result<Inputs, serde_json::Error> {
        let set = |name: &str, value: Option<&Message>| {
            let text = value.map(ToString::to_string).unwrap_or_default();
            (InputName::from(name), InputValue::from(text))
        };
        let results = Message::from(serde_json::to_string(&self.all())?);
        let plan = Message::from(self.plan.to_string());
        Ok([
            set("results", Some(&results)),
            set("plan-result", Some(&plan)),
            set("pass", self.pass.as_ref()),
            set("fail", self.fail.as_ref()),
        ]
        .into_iter()
        .collect())
    }

    /// The same case with `fail` and `pass` unset, so the jobs decide.
    pub fn judged(&self) -> Self {
        Self {
            fail: None,
            pass: None,
            ..self.clone()
        }
    }
}
