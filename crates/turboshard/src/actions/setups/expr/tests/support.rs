//! Fixtures and a scratch workspace for the expression properties.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::actions::setups::expr::{ExprContext, ExprError, Status, Value};

/// A numbered file's contents.
type Numbered = (u8, Vec<u8>);

/// One documented example.
#[derive(Debug, Deserialize)]
pub(in crate::actions::setups::expr) struct Case {
    /// The expression.
    pub(in crate::actions::setups::expr) expr: String,
    /// What the docs say it gives.
    result: serde_json::Value,
}

/// The docs' examples with the contexts they read.
#[derive(Debug, Deserialize)]
struct DocsFile {
    /// The contexts, by name.
    contexts: serde_json::Value,
    /// The examples.
    cases: Vec<Case>,
}

/// The fixture and an evaluation context built from it.
pub(in crate::actions::setups::expr) struct Docs {
    /// The examples.
    fixture: DocsFile,
    /// The contexts.
    context: ExprContext,
}

/// A temporary workspace holding files.
pub(in crate::actions::setups::expr) struct Workspace {
    /// The directory, removed on drop.
    dir: tempfile::TempDir,
}

impl Case {
    /// The documented value.
    pub(in crate::actions::setups::expr) fn expected(&self) -> Value {
        Value::from_json(&self.result)
    }
}

impl Docs {
    /// A context from the contexts object.
    fn from(
        contexts: &serde_json::Value,
        workspace: std::path::PathBuf,
    ) -> ExprContext {
        let part = |name: &str| {
            contexts.get(name).map_or(Value::Null, Value::from_json)
        };
        ExprContext {
            github: part("github"),
            runner: Value::Null,
            env: part("env"),
            matrix: part("matrix"),
            steps: Value::Null,
            inputs: None,
            status: Status::Success,
            workspace,
        }
    }

    /// The docs' examples and contexts.
    pub(in crate::actions::setups::expr) fn load() -> Self {
        let fixture: DocsFile =
            serde_json::from_str(include_str!("../fixtures/docs.json"))
                .unwrap_or_else(|_| DocsFile {
                    contexts: serde_json::Value::Null,
                    cases: Vec::new(),
                });
        let context =
            Self::from(&fixture.contexts, std::path::PathBuf::from("."));
        Self { fixture, context }
    }

    /// No contexts at all.
    pub(in crate::actions::setups::expr) fn empty() -> Self {
        let fixture = DocsFile {
            contexts: serde_json::Value::Null,
            cases: Vec::new(),
        };
        let context =
            Self::from(&fixture.contexts, std::path::PathBuf::from("."));
        Self { fixture, context }
    }

    /// How many examples there are.
    pub(in crate::actions::setups::expr) fn len(&self) -> usize {
        self.fixture.cases.len()
    }

    /// Example `index`, wrapping.
    pub(in crate::actions::setups::expr) fn case(
        &self,
        index: usize,
    ) -> Option<&Case> {
        let at = index.checked_rem(self.len())?;
        self.fixture.cases.get(at)
    }

    /// The evaluation context.
    pub(in crate::actions::setups::expr) fn context(&self) -> &ExprContext {
        &self.context
    }

    /// Interpolates text.
    pub(in crate::actions::setups::expr) fn interpolate(
        &self,
        text: &str,
    ) -> Result<String, ExprError> {
        self.context.interpolate(text)
    }

    /// Evaluates one expression.
    pub(in crate::actions::setups::expr) fn evaluate(
        &self,
        body: &str,
    ) -> Result<Value, ExprError> {
        self.context.evaluate(body)
    }
}

impl Workspace {
    /// A workspace with `f<n>.txt` for each distinct `n`, holding the bytes.
    pub(in crate::actions::setups::expr) fn with(
        files: &[Numbered],
    ) -> std::io::Result<Self> {
        let dir = tempfile::tempdir()?;
        let mut seen = BTreeSet::new();
        for (n, bytes) in files {
            if seen.insert(*n) {
                std::fs::write(dir.path().join(format!("f{n}.txt")), bytes)
                    .ok();
            }
        }
        Ok(Self { dir })
    }

    /// `hashFiles` over the patterns.
    pub(in crate::actions::setups::expr) fn hash(
        &self,
        patterns: &[&str],
    ) -> String {
        let args: Vec<String> =
            patterns.iter().map(|p| format!("'{p}'")).collect();
        let mut docs = Docs::empty();
        docs.context.workspace = self.dir.path().to_path_buf();
        let text = docs.evaluate(&format!("hashFiles({})", args.join(", ")));
        text.map(|v| v.render()).unwrap_or_default()
    }
}
