//! The parser that lists the strings in the `tags` of every task in a
//! `turbo.json`.

use jsonc_parser::ast::{ObjectProp, Value};
use jsonc_parser::{CollectOptions, ParseOptions, parse_to_ast};
use miette::SourceSpan;

/// A string in the `tags` of one task.
pub(super) struct TagLiteral {
    /// The name of the task whose `tags` hold the literal.
    pub(super) task: String,
    /// The tag without its quotes.
    pub(super) tag: String,
    /// The span of the quoted literal in the file.
    pub(super) at: SourceSpan,
}

impl TagLiteral {
    /// Lists every tag of every task in the `turbo.json` text; unparsable text
    /// gives an empty list.
    pub(super) fn list_in_tasks(text: &str) -> Vec<Self> {
        let (collect, parse) =
            (CollectOptions::default(), ParseOptions::default());
        parse_to_ast(text, &collect, &parse)
            .ok()
            .and_then(|parsed| parsed.value)
            .and_then(|root| root.as_object()?.get_object("tasks").cloned())
            .into_iter()
            .flat_map(|tasks| tasks.properties)
            .flat_map(|task| Self::list_in_task(&task))
            .collect()
    }

    /// Lists the tags of one task.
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
