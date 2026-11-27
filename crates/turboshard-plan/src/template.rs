//! Templates: `{name}` variables, `{{` and `}}` escapes.

use std::fmt;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::context::TemplateContext;
use crate::names::{InputText, Rendered, TemplateText, TemplateVariable};

/// A variable a template can name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, TypeGenerator)]
pub enum Var {
    /// The workflow run's id.
    RunId,
    /// The workflow run's attempt.
    RunAttempt,
    /// The commit.
    Sha,
    /// The triggering event.
    Event,
    /// The shard's job group.
    Group,
    /// The shard's pool.
    Pool,
    /// The shard's position in its group, from 1.
    Index,
    /// The pool's vcpus.
    Cpus,
    /// The pool's memory in gigabytes.
    Ram,
    /// The pool's concurrency.
    Concurrency,
    /// Test-runner workers per task.
    Workers,
    /// A key of the plan's `vars` input.
    User(TemplateVariable),
}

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

/// A template that doesn't parse or can't render.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    /// A `{` with no `}` after it.
    #[error(
        "`{{` is never closed in template `{template}`; write `{{{{` for a literal brace"
    )]
    Unclosed {
        /// The template as written.
        template: InputText,
    },
    /// A `}` that closes nothing.
    #[error(
        "`}}` closes nothing in template `{template}`; write `}}}}` for a literal brace"
    )]
    Unmatched {
        /// The template as written.
        template: InputText,
    },
    /// A variable with no name, or a name with odd characters.
    #[error(
        "`{name}` is not a variable name in template `{template}`; use letters, digits, `_` and `-`"
    )]
    BadName {
        /// The template as written.
        template: InputText,
        /// What sat between the braces.
        name: InputText,
    },
    /// A variable that is neither built in nor in the `vars` input.
    #[error(
        "unknown variable `{name}` in template `{template}`; set it in the vars input, or use one of run_id, run_attempt, sha, event, group, pool, index, cpus, ram, concurrency, workers"
    )]
    Unknown {
        /// The template as written.
        template: InputText,
        /// The variable.
        name: TemplateVariable,
    },
}

/// Whether a rendered `when` lets an overlay apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    /// Neither empty nor `false`.
    Applies,
    /// Empty or `false`.
    Skipped,
}

impl FromStr for Condition {
    type Err = std::convert::Infallible;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(match raw.trim() {
            "" | "false" => Self::Skipped,
            _ => Self::Applies,
        })
    }
}

impl Rendered {
    /// Whether this, read as an overlay's `when`, lets it apply.
    #[must_use]
    pub fn condition(&self) -> Condition {
        self.0.parse().unwrap_or(Condition::Skipped)
    }
}

impl Var {
    /// The name a template writes.
    fn name(&self) -> &str {
        match self {
            Self::RunId => "run_id",
            Self::RunAttempt => "run_attempt",
            Self::Sha => "sha",
            Self::Event => "event",
            Self::Group => "group",
            Self::Pool => "pool",
            Self::Index => "index",
            Self::Cpus => "cpus",
            Self::Ram => "ram",
            Self::Concurrency => "concurrency",
            Self::Workers => "workers",
            Self::User(TemplateVariable(name)) => name,
        }
    }

    /// The value for one shard, or none when the `vars` input lacks it.
    fn value(&self, ctx: &TemplateContext<'_>) -> Option<String> {
        Some(match self {
            Self::RunId => ctx.run.run_id.0.to_string(),
            Self::RunAttempt => ctx.run.run_attempt.0.to_string(),
            Self::Sha => ctx.run.sha.0.clone(),
            Self::Event => ctx.run.event.0.clone(),
            Self::Group => ctx.group.0.clone(),
            Self::Pool => ctx.pool.0.clone(),
            Self::Index => ctx.index.0.to_string(),
            Self::Cpus => ctx.profile.cpus.0.to_string(),
            Self::Ram => ctx.profile.ram().0.to_string(),
            Self::Concurrency => ctx.profile.concurrency.0.to_string(),
            Self::Workers => ctx.profile.workers().0.to_string(),
            Self::User(name) => ctx.vars.get(name)?.0.clone(),
        })
    }
}

impl FromStr for Var {
    type Err = std::convert::Infallible;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(match name {
            "run_id" => Self::RunId,
            "run_attempt" => Self::RunAttempt,
            "sha" => Self::Sha,
            "event" => Self::Event,
            "group" => Self::Group,
            "pool" => Self::Pool,
            "index" => Self::Index,
            "cpus" => Self::Cpus,
            "ram" => Self::Ram,
            "concurrency" => Self::Concurrency,
            "workers" => Self::Workers,
            other => Self::User(TemplateVariable::from(other)),
        })
    }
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

/// Reads a template's characters into parts.
struct Reader<'a> {
    /// The template as written.
    raw: &'a str,
    /// Characters not yet read.
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    /// Literal text since the last variable.
    text: String,
    /// Parts read so far.
    parts: Vec<Part>,
}

impl<'a> Reader<'a> {
    /// Starts at the beginning of `raw`.
    fn new(raw: &'a str) -> Self {
        Self {
            raw,
            chars: raw.chars().peekable(),
            text: String::new(),
            parts: Vec::new(),
        }
    }

    /// The template as the error messages show it.
    fn template(&self) -> InputText {
        InputText::from(self.raw)
    }

    /// Moves the literal text into a part.
    fn flush(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.parts.push(Part::Text(TemplateText(text)));
        }
    }

    /// Reads a variable name after `{`, through its `}`.
    fn variable(&mut self) -> Result<(), TemplateError> {
        let mut name = String::new();
        loop {
            match self.chars.next() {
                None => {
                    return Err(TemplateError::Unclosed {
                        template: self.template(),
                    });
                }
                Some('}') => break,
                Some(c) => name.push(c),
            }
        }
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-');
        if !valid {
            let name = InputText(name);
            return Err(TemplateError::BadName {
                template: self.template(),
                name,
            });
        }
        self.flush();
        let Ok(var) = name.parse::<Var>();
        self.parts.push(Part::Var(var));
        Ok(())
    }

    /// Reads one character, or one variable.
    fn step(&mut self, c: char) -> Result<(), TemplateError> {
        let next = self.chars.peek().copied();
        match (c, next) {
            ('{', Some('{')) | ('}', Some('}')) => {
                self.chars.next();
                self.text.push(c);
            }
            ('{', _) => self.variable()?,
            ('}', _) => {
                return Err(TemplateError::Unmatched {
                    template: self.template(),
                });
            }
            (other, _) => self.text.push(other),
        }
        Ok(())
    }
}

impl FromStr for Template {
    type Err = TemplateError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut reader = Reader::new(raw);
        while let Some(c) = reader.chars.next() {
            reader.step(c)?;
        }
        reader.flush();
        Ok(Self {
            parts: reader.parts,
        })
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

impl Serialize for Template {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Template {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(de)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for Template {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Template".into()
    }

    fn json_schema(
        generator: &mut schemars::SchemaGenerator,
    ) -> schemars::Schema {
        String::json_schema(generator)
    }
}

#[cfg(test)]
mod tests;
