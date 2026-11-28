//! What goes wrong when a template parses or renders.

use crate::names::{InputText, TemplateVariable};

/// A template that doesn't parse or can't render.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    /// A `{` with no `}` after it.
    #[error(
        "`{{` is never closed in template `{template}`; \
         write `{{{{` for a literal brace"
    )]
    Unclosed {
        /// The template as written.
        template: InputText,
    },
    /// A `}` that closes nothing.
    #[error(
        "`}}` closes nothing in template `{template}`; \
         write `}}}}` for a literal brace"
    )]
    Unmatched {
        /// The template as written.
        template: InputText,
    },
    /// A variable with no name, or a name with odd characters.
    #[error(
        "`{name}` is not a variable name in template `{template}`; \
         use letters, digits, `_` and `-`"
    )]
    BadName {
        /// The template as written.
        template: InputText,
        /// What sat between the braces.
        name: InputText,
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
