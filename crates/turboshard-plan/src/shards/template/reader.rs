//! The parser that reads a template's text into literal parts and variables.

use std::ops::ControlFlow;
use std::str::FromStr;

use super::var::is_variable_name;
use super::{ShardTemplate, TemplatePart, TemplateVar};
use crate::error::PlanError;
use crate::names::{InputText, ReasonText};

/// Reads a template's characters into parts.
struct TemplateReader<'a> {
    /// The template as written.
    raw: &'a str,
    /// The characters that the reader has not read yet.
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    /// The literal text collected since the last variable.
    text: String,
    /// The parts read so far.
    parts: Vec<TemplatePart>,
}

impl<'a> TemplateReader<'a> {
    /// Starts a reader at the beginning of `raw`.
    fn new(raw: &'a str) -> Self {
        Self {
            raw,
            chars: raw.chars().peekable(),
            text: String::new(),
            parts: Vec::new(),
        }
    }

    /// Moves the collected literal text into a part.
    fn flush_literal(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.parts.push(TemplatePart::Text(text));
        }
    }

    /// Builds the error for this template, with a reason that says what is
    /// wrong with it.
    fn report_malformed(&self, reason: &str) -> PlanError {
        PlanError::MalformedTemplate {
            template: InputText::from(self.raw),
            reason: ReasonText::from(reason),
        }
    }

    /// Reads a variable name after `{`, through its closing `}`.
    fn read_variable(&mut self) -> Result<(), PlanError> {
        let closed =
            self.chars.by_ref().try_fold(String::new(), |mut name, c| {
                if c == '}' {
                    ControlFlow::Break(name)
                } else {
                    name.push(c);
                    ControlFlow::Continue(name)
                }
            });
        let name = closed.break_value().ok_or_else(|| {
            let reason = "`{` is never closed; write `{{` for a literal brace";
            self.report_malformed(reason)
        })?;
        if is_variable_name(&name) {
            self.flush_literal();
            let Ok(var) = name.parse::<TemplateVar>();
            self.parts.push(TemplatePart::Var(var));
            Ok(())
        } else {
            let text = format!(
                "`{name}` is not a variable name; use letters, digits, `_` \
                 and `-`, or `needs.` or `has.` before a capability"
            );
            Err(self.report_malformed(&text))
        }
    }

    /// Reads one character, or one variable when the character opens one.
    fn read_char(&mut self, c: char) -> Result<(), PlanError> {
        let next = self.chars.peek().copied();
        match (c, next) {
            ('{', Some('{')) | ('}', Some('}')) => {
                self.chars.next();
                self.text.push(c);
                Ok(())
            }
            ('{', _) => self.read_variable(),
            ('}', _) => Err(self.report_malformed(
                "`}` closes nothing; write `}}` for a literal brace",
            )),
            (other, _) => {
                self.text.push(other);
                Ok(())
            }
        }
    }
}

impl FromStr for ShardTemplate {
    type Err = PlanError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut reader = TemplateReader::new(raw);
        while let Some(c) = reader.chars.next() {
            reader.read_char(c)?;
        }
        reader.flush_literal();
        Ok(Self {
            parts: reader.parts,
        })
    }
}
