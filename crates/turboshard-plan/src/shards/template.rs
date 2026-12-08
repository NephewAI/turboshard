//! The [`ShardTemplate`] type: text with `{name}` variables and `{{` and `}}`
//! escapes.

mod reader;
mod var;

use std::borrow::Cow;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::error::PlanError;
use crate::names::{InputText, Rendered, TemplateVariable};
use crate::shards::context::TemplateContext;

pub use var::TemplateVar;

/// # Template Part
///
/// One piece of a parsed template, which is either literal text or a variable.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum TemplatePart {
    /// Text that rendering copies as written.
    Text(
        #[generator(
            produce::<String>().with().chars('{'..='}').len(1usize..=3)
        )]
        String,
    ),
    /// A variable that rendering replaces with its value.
    Var(TemplateVar),
}

/// # Shard Template
///
/// Text with `{name}` variables that the planner fills in for each shard. It is
/// parsed when it loads, so a stray brace or a bad variable name fails early.
///
/// # Examples
///
/// ```
/// use turboshard_plan::ShardTemplate;
///
/// let template: ShardTemplate = "{{{pool}}}".parse().unwrap();
/// assert_eq!(template.to_string(), "{{{pool}}}");
/// assert!("{pool".parse::<ShardTemplate>().is_err());
/// ```
#[derive(Debug, Clone, TypeGenerator, SerializeDisplay, DeserializeFromStr)]
pub struct ShardTemplate {
    /// The pieces of the template, in order.
    #[generator(produce::<Vec<_>>().with().len(0usize..=4))]
    pub parts: Vec<TemplatePart>,
}

impl PartialEq for ShardTemplate {
    /// Returns whether two templates write the same text.
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for ShardTemplate {}

impl ShardTemplate {
    /// # Template Variable Names
    ///
    /// Returns the variables that the template names, in order.
    pub fn named_variables(&self) -> impl Iterator<Item = &TemplateVar> {
        self.parts.iter().filter_map(|part| match part {
            TemplatePart::Var(var) => Some(var),
            TemplatePart::Text(_) => None,
        })
    }

    /// # Render For Shard
    ///
    /// Fills in the variables for one shard, and fails when a variable has no
    /// value.
    pub fn render_shard(
        &self,
        ctx: &TemplateContext<'_>,
    ) -> Result<Rendered, PlanError> {
        let pieces = self.parts.iter().map(|part| match part {
            TemplatePart::Text(text) => Ok(Cow::Borrowed(text.as_str())),
            TemplatePart::Var(var) => var
                .shard_value(ctx)
                .map(Cow::Owned)
                .ok_or_else(|| PlanError::UnknownVariable {
                    template: InputText(self.to_string()),
                    name: TemplateVariable::from(var.to_string()),
                }),
        });
        pieces.collect::<Result<String, _>>().map(Rendered)
    }
}

impl fmt::Display for ShardTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.parts.iter().try_for_each(|part| match part {
            TemplatePart::Text(text) => {
                let text = text.replace('{', "{{").replace('}', "}}");
                f.write_str(&text)
            }
            TemplatePart::Var(var) => write!(f, "{{{var}}}"),
        })
    }
}

impl Rendered {
    /// Returns whether a rendered `when` lets its overlay apply, which means it
    /// is neither empty nor `false`.
    pub(crate) fn is_truthy(&self) -> bool {
        let text = self.0.trim();
        !text.is_empty() && text.parse::<bool>() != Ok(false)
    }
}

impl JsonSchema for ShardTemplate {
    fn schema_name() -> Cow<'static, str> {
        "Template".into()
    }

    fn json_schema(
        generator: &mut schemars::SchemaGenerator,
    ) -> schemars::Schema {
        String::json_schema(generator)
    }
}

#[cfg(test)]
mod template_tests;
