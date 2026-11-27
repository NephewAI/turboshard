//! Templates: `{name}` variables, `{{` and `}}` escapes.

mod condition;
mod error;
mod reader;
mod var;
mod wire;

use std::fmt;

use bolero_generator::{TypeGenerator, produce};

use crate::context::TemplateContext;
use crate::names::{InputText, Rendered, TemplateText, TemplateVariable};

pub use condition::Condition;
pub use error::TemplateError;
pub use var::Var;

/// One piece of a template.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Part {
    /// Text copied as written.
    Text(TemplateText),
    /// A variable replaced when rendering.
    Var(Var),
}

/// Text with `{name}` variables, parsed as it loads.
///
/// # Examples
///
/// ```
/// use turboshard_plan::Template;
///
/// let template: Template = "{{{pool}}}".parse().unwrap();
/// assert_eq!(template.to_string(), "{{{pool}}}");
/// assert!("{pool".parse::<Template>().is_err());
/// ```
#[derive(Debug, Clone, TypeGenerator)]
pub struct Template {
    /// The pieces in order.
    #[generator(produce::<Vec<_>>().with().len(0usize..=4))]
    pub parts: Vec<Part>,
}

impl PartialEq for Template {
    /// Templates are equal when they write the same text.
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for Template {}

impl Template {
    /// The variables the template names, in order.
    pub fn variables(&self) -> impl Iterator<Item = &Var> {
        self.parts.iter().filter_map(|part| match part {
            Part::Var(var) => Some(var),
            Part::Text(_) => None,
        })
    }

    /// Fills the variables in for one shard.
    pub fn render(
        &self,
        ctx: &TemplateContext<'_>,
    ) -> Result<Rendered, TemplateError> {
        let mut out = String::new();
        for part in &self.parts {
            match part {
                Part::Text(TemplateText(text)) => out.push_str(text),
                Part::Var(var) => {
                    let value = var.value(ctx).ok_or_else(|| {
                        TemplateError::Unknown {
                            template: InputText(self.to_string()),
                            name: TemplateVariable::from(var.name()),
                        }
                    })?;
                    out.push_str(&value);
                }
            }
        }
        Ok(Rendered(out))
    }
}

impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in &self.parts {
            match part {
                Part::Text(TemplateText(text)) => {
                    let text = text.replace('{', "{{").replace('}', "}}");
                    f.write_str(&text)?;
                }
                Part::Var(var) => write!(f, "{{{}}}", var.name())?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
