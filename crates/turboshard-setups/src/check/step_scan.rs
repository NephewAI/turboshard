//! What a setup's texts hold: expression problems and step reads.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use github_actions_expressions::Expr;

use super::invalid_setup_error::InvalidSetupError;
use crate::expr::{ContextName, ExprError, TemplatePiece};
use crate::step_spec::StepSpec;

/// Which `${{ }}` contexts are in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScanScope {
    /// The config's own steps: no `inputs`.
    Config,
    /// A composite action's steps.
    Composite,
}

/// What a setup's texts hold.
#[derive(Default)]
pub(super) struct StepScan {
    /// What is wrong.
    pub(super) problems: Vec<InvalidSetupError>,
    /// The ids `steps.<id>` reads.
    pub(super) reads: BTreeSet<StepId>,
}

impl StepScan {
    /// Reads every expression in `text` for problems and `steps.<id>` reads.
    pub(super) fn scan_text(&mut self, text: &str, scope: ScanScope) {
        self.scan_pieces(TemplatePiece::split_template(text), scope);
    }

    /// Reads an `if`, which is an expression as it stands unless it has `${{`.
    pub(super) fn scan_condition(&mut self, text: &str, scope: ScanScope) {
        let pieces = if text.contains("${{") {
            TemplatePiece::split_template(text)
        } else {
            Ok(vec![TemplatePiece::Expression(text)])
        };
        self.scan_pieces(pieces, scope);
    }

    /// Checks the expressions among some pieces.
    fn scan_pieces(
        &mut self,
        pieces: Result<Vec<TemplatePiece<'_>>, ExprError>,
        scope: ScanScope,
    ) {
        match pieces {
            Err(error) => {
                self.problems.push(InvalidSetupError::Expression(error));
            }
            Ok(pieces) => pieces.into_iter().for_each(|piece| {
                if let TemplatePiece::Expression(body) = piece {
                    self.scan_body(body, scope);
                }
            }),
        }
    }

    /// Parses one expression and checks the contexts it reads.
    fn scan_body(&mut self, body: &str, scope: ScanScope) {
        let parsed = match Expr::parse(body) {
            Ok(parsed) => parsed,
            Err(error) => {
                self.problems.push(InvalidSetupError::Expression(
                    ExprError::Parse {
                        text: String::from(body),
                        reason: error.to_string(),
                    },
                ));
                return;
            }
        };
        for (context, _) in parsed.contexts() {
            self.scan_context_read(
                &context.as_pattern().unwrap_or_default(),
                scope,
            );
        }
    }

    /// Checks one context read, written as `name.part.part`.
    fn scan_context_read(&mut self, pattern: &str, scope: ScanScope) {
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
            ContextName::Inputs if scope == ScanScope::Config => {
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

    /// Reads a step's texts.
    pub(super) fn scan_step(&mut self, step: &StepSpec, scope: ScanScope) {
        for text in step.step_texts() {
            self.scan_text(text.as_ref(), scope);
        }
        if let Some(condition) = &step.condition {
            self.scan_condition(condition.as_ref(), scope);
        }
    }
}
