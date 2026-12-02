//! Templates: `{name}` variables, `{{` and `}}` escapes.

mod overlay_condition;
mod template_error;
mod template_reader;
mod template_serde;
mod template_var;

use std::borrow::Cow;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};

use crate::names::{InputText, Rendered, TemplateText, TemplateVariable};
use crate::template_context::TemplateContext;

pub use overlay_condition::OverlayCondition;
pub use template_error::TemplateError;
pub use template_var::TemplateVar;

/// One piece of a template.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum TemplatePart {
    /// Text copied as written.
    Text(TemplateText),
    /// A variable replaced when rendering.
    Var(TemplateVar),
}

/// Text with `{name}` variables, parsed as it loads.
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
#[derive(Debug, Clone, TypeGenerator)]
pub struct ShardTemplate {
    /// The pieces in order.
    #[generator(produce::<Vec<_>>().with().len(0usize..=4))]
    pub parts: Vec<TemplatePart>,
}

impl PartialEq for ShardTemplate {
    /// Templates are equal when they write the same text.
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for ShardTemplate {}

impl ShardTemplate {
    /// The variables the template names, in order.
    pub fn named_variables(&self) -> impl Iterator<Item = &TemplateVar> {
        self.parts.iter().filter_map(|part| match part {
            TemplatePart::Var(var) => Some(var),
            TemplatePart::Text(_) => None,
        })
    }

    /// Fills the variables in for one shard.
    pub fn render_shard(
        &self,
        ctx: &TemplateContext<'_>,
    ) -> Result<Rendered, TemplateError> {
        let pieces = self.parts.iter().map(|part| match part {
            TemplatePart::Text(TemplateText(text)) => {
                Ok(Cow::Borrowed(text.as_str()))
            }
            TemplatePart::Var(var) => var
                .shard_value(ctx)
                .map(Cow::Owned)
                .ok_or_else(|| TemplateError::Unknown {
                    template: InputText(self.to_string()),
                    name: TemplateVariable::from(
                        var.variable_name().into_owned(),
                    ),
                }),
        });
        pieces.collect::<Result<String, _>>().map(Rendered)
    }
}

impl fmt::Display for ShardTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.parts.iter().try_for_each(|part| match part {
            TemplatePart::Text(TemplateText(text)) => {
                let text = text.replace('{', "{{").replace('}', "}}");
                f.write_str(&text)
            }
            TemplatePart::Var(var) => write!(f, "{{{}}}", var.variable_name()),
        })
    }
}

#[cfg(test)]
mod tests;
