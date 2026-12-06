//! The strings in the `tags` of a turbo.json's tasks.

use jsonc_parser::ast::{ObjectProp, Value};
use jsonc_parser::{CollectOptions, ParseOptions, parse_to_ast};
use miette::SourceSpan;

/// A string in a task's `tags`.
pub(super) struct TagLiteral {
    /// The task whose `tags` hold it.
    pub(super) task: String,
    /// The tag, unquoted.
    pub(super) tag: String,
    /// Where the quoted literal is.
    pub(super) at: SourceSpan,
}

impl TagLiteral {
    /// Every tag of every task in the turbo.json `text`.
    pub(super) fn list_in_tasks(text: &str) -> Vec<Self> {
        let (collect, parse) =
            (CollectOptions::default(), ParseOptions::default());
        parse_to_ast(text, &collect, &parse)
            .ok()
            .and_then(|parsed| parsed.value)
            .and_then(|root| match root {
                Value::Object(root) => root.get_object("tasks").cloned(),
                _ => None,
            })
            .into_iter()
            .flat_map(|tasks| tasks.properties)
            .flat_map(|task| Self::list_in_task(&task))
            .collect()
    }

    /// The tags of one task.
    fn list_in_task(task: &ObjectProp<'_>) -> Vec<Self> {
        let name = task.name.as_str().to_owned();
        let tags = task.value.as_object().and_then(|def| def.get_array("tags"));
        let literals = tags.into_iter().flat_map(|tags| &tags.elements);
        literals
            .filter_map(Value::as_string_lit)
            .map(|literal| Self {
                task: name.clone(),
                tag: literal.value.to_string(),
                at: SourceSpan::from(literal.range.start..literal.range.end),
            })
            .collect()
    }
}
