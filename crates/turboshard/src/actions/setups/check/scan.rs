//! What a setup's texts hold: expression problems and step reads.

use std::collections::BTreeSet;

use github_actions_expressions::Expr;

use super::problem::Problem;
use crate::actions::setups::expr::{ContextName, ExprError, ExprText, Piece};
use crate::actions::setups::spec::StepId;
use crate::actions::setups::stepspec::StepSpec;
use crate::environment::Reason;

/// Which `${{ }}` contexts are in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    /// The config's own steps: no `inputs`.
    Config,
    /// A composite action's steps.
    Composite,
}

/// What a setup's texts hold.
#[derive(Default)]
pub(super) struct Scan {
    /// What is wrong.
    pub(super) problems: Vec<Problem>,
    /// The ids `steps.<id>` reads.
    pub(super) reads: BTreeSet<StepId>,
}

impl Scan {
    /// Reads every expression in `text` for problems and `steps.<id>` reads.
    pub(super) fn text(&mut self, text: &str, scope: Scope) {
        self.pieces(Piece::split(text), scope);
    }

    /// Reads an `if`, which is an expression as it stands unless it has `${{`.
    pub(super) fn condition(&mut self, text: &str, scope: Scope) {
        let pieces = if text.contains("${{") {
            Piece::split(text)
        } else {
            Ok(vec![Piece::Expression(text)])
        };
        self.pieces(pieces, scope);
    }

    /// Checks the expressions among some pieces.
    fn pieces(
        &mut self,
        pieces: Result<Vec<Piece<'_>>, ExprError>,
        scope: Scope,
    ) {
        match pieces {
            Err(error) => self.problems.push(Problem::Expression(error)),
            Ok(pieces) => pieces.into_iter().for_each(|piece| {
                if let Piece::Expression(body) = piece {
                    self.body(body, scope);
                }
            }),
        }
    }

    /// Parses one expression and checks the contexts it reads.
    fn body(&mut self, body: &str, scope: Scope) {
        let parsed = match Expr::parse(body) {
            Ok(parsed) => parsed,
            Err(error) => {
                self.problems.push(Problem::Expression(ExprError::Parse {
                    text: ExprText::from(body),
                    reason: Reason::from(error.to_string()),
                }));
                return;
            }
        };
        for (context, _) in parsed.contexts() {
            self.read(&context.as_pattern().unwrap_or_default(), scope);
        }
    }

    /// Checks one context read, written as `name.part.part`.
    fn read(&mut self, pattern: &str, scope: Scope) {
        let mut parts = pattern.split('.');
        let name: ContextName = parts
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(ContextName::Other);
        match name {
            ContextName::Steps if scope == Scope::Config => {
                if let Some(id) = parts.next().filter(|id| !id.contains('*')) {
                    self.reads.insert(StepId::from(id));
                }
            }
            ContextName::Inputs if scope == Scope::Config => {
                self.problems.push(Problem::InputsOutsideAction);
            }
            ContextName::Secrets
            | ContextName::Vars
            | ContextName::Needs
            | ContextName::Strategy => {
                self.problems.push(Problem::Unavailable { context: name });
            }
            _ => {}
        }
    }

    /// Reads a step's texts.
    pub(super) fn step(&mut self, step: &StepSpec, scope: Scope) {
        for text in step.texts() {
            self.text(text.as_ref(), scope);
        }
        if let Some(condition) = &step.condition {
            self.condition(condition.as_ref(), scope);
        }
    }
}
