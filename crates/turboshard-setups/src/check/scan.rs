//! This module scans the texts of a setup for expression problems and for reads
//! of other steps' outputs.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use github_actions_expressions::Expr;

use crate::InvalidSetupError;
use crate::expr::{ContextName, TemplatePiece};
use crate::runner::spec::StepSpec;

/// Collects what the texts of a setup hold: the problems and the step ids that
/// expressions read.
#[derive(Default)]
pub(super) struct StepScan {
    /// The problems found in the scanned texts.
    pub(super) problems: Vec<InvalidSetupError>,
    /// The ids that `steps.<id>` expressions read.
    pub(super) reads: BTreeSet<StepId>,
}

impl StepScan {
    /// Reads every expression in `text`, recording problems and `steps.<id>`
    /// reads.
    pub(super) fn scan_text(&mut self, text: &str) {
        self.scan_pieces(TemplatePiece::split_template(text));
    }

    /// Reads an `if` condition, which is an expression as written unless it
    /// contains `${{`.
    pub(super) fn scan_condition(&mut self, text: &str) {
        let pieces = if text.contains("${{") {
            TemplatePiece::split_template(text)
        } else {
            Ok(vec![TemplatePiece::Expression(text)])
        };
        self.scan_pieces(pieces);
    }

    /// Checks the expressions among the pieces of a split text.
    fn scan_pieces(
        &mut self,
        pieces: Result<Vec<TemplatePiece<'_>>, InvalidSetupError>,
    ) {
        match pieces {
            Err(error) => {
                self.problems.push(error);
            }
            Ok(pieces) => pieces.into_iter().for_each(|piece| {
                if let TemplatePiece::Expression(body) = piece {
                    self.scan_body(body);
                }
            }),
        }
    }

    /// Parses one expression and checks the contexts that it reads.
    fn scan_body(&mut self, body: &str) {
        let parsed = match Expr::parse(body) {
            Ok(parsed) => parsed,
            Err(error) => {
                self.problems.push(InvalidSetupError::ExprParse {
                    text: String::from(body),
                    reason: error.to_string(),
                });
                return;
            }
        };
        for (context, _) in parsed.contexts() {
            self.scan_context_read(&context.as_pattern().unwrap_or_default());
        }
    }

    /// Checks one context read, written as `name.part.part`.
    fn scan_context_read(&mut self, pattern: &str) {
        let mut parts = pattern.split('.');
        let name: ContextName = parts
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(ContextName::Unknown);
        match name {
            ContextName::Steps => {
                if let Some(id) = parts.next().filter(|id| !id.contains('*')) {
                    self.reads.insert(StepId::from(id));
                }
            }
            ContextName::Inputs => {
                self.problems.push(InvalidSetupError::InputsOutsideAction);
            }
            ContextName::Secrets
            | ContextName::Vars
            | ContextName::Needs
            | ContextName::Strategy => {
                self.problems
                    .push(InvalidSetupError::Unavailable { context: name });
            }
            _ => {}
        }
    }

    /// Reads the texts of a step and its `if` condition.
    pub(super) fn scan_step(&mut self, step: &StepSpec) {
        for text in step.step_texts() {
            self.scan_text(text.as_ref());
        }
        if let Some(condition) = &step.condition {
            self.scan_condition(condition.as_ref());
        }
    }
}

#[cfg(test)]
mod scan_tests;
