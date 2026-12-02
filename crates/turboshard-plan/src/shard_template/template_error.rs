//! What goes wrong when a template parses or renders.

use crate::names::{CapName, InputText, ReasonText, TemplateVariable};

/// A template that doesn't parse or can't render.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    /// A template with a stray brace or a bad variable name.
    #[error("template `{template}` is malformed: {reason}")]
    Malformed {
        /// The template as written.
        template: InputText,
        /// What is wrong with it, and how to write it.
        reason: ReasonText,
    },
    /// A variable that is neither built in nor in the `vars` input.
    #[error(
        "unknown variable `{name}` in template `{template}`; \
         set it in the vars input, or use one of run_id, run_attempt, sha, \
         event, group, pool, index, cpus, ram, concurrency, workers"
    )]
    Unknown {
        /// The template as written.
        template: InputText,
        /// The variable.
        name: TemplateVariable,
    },
    /// A `needs.` or `has.` variable naming no capability the config has.
    #[error(
        "unknown capability `{name}` in template `{template}`; \
         define it under capabilities"
    )]
    UnknownCapability {
        /// The template as written.
        template: InputText,
        /// The capability.
        name: CapName,
    },
    /// A word of a rendered `except` that is no task id.
    #[error(
        "`{word}` in the rendering of `{template}` is not a task id; \
         write `package#task`"
    )]
    BadTaskId {
        /// The template as written.
        template: InputText,
        /// The word.
        word: InputText,
    },
}
