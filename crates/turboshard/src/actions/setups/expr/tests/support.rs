//! The fixture and an evaluation context built from it.

use std::path::PathBuf;

use super::fixture::{Case, DocsFile};
use crate::actions::setups::expr::{ExprContext, ExprError, Value};

/// The fixture and an evaluation context built from it.
pub(in crate::actions::setups::expr) struct Docs {
    /// The examples.
    fixture: DocsFile,
    /// The contexts.
    context: ExprContext,
}

impl Docs {
    /// The docs' examples and contexts.
    pub(in crate::actions::setups::expr) fn load() -> Self {
        let fixture = DocsFile::load();
        let context = fixture.context(PathBuf::from("."));
        Self { fixture, context }
    }

    /// No contexts at all.
    pub(in crate::actions::setups::expr) fn empty() -> Self {
        let fixture = DocsFile::empty();
        let context = fixture.context(PathBuf::from("."));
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
