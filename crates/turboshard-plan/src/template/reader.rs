//! Reading a template's text into parts.

use std::ops::ControlFlow;
use std::str::FromStr;

use super::{ShardTemplate, TemplateError, TemplatePart, TemplateVar};
use crate::names::{InputText, ReasonText, TemplateText};

/// Reads a template's characters into parts.
struct TemplateReader<'a> {
    /// The template as written.
    raw: &'a str,
    /// Characters not yet read.
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    /// Literal text since the last variable.
    text: String,
    /// Parts read so far.
    parts: Vec<TemplatePart>,
}

impl<'a> TemplateReader<'a> {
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
    fn template_text(&self) -> InputText {
        InputText::from(self.raw)
    }

    /// Moves the literal text into a part.
    fn flush_literal(&mut self) {
        if !self.text.is_empty() {
            let text = std::mem::take(&mut self.text);
            self.parts.push(TemplatePart::Text(TemplateText(text)));
        }
    }

    /// The error for this template, with what is wrong with it.
    fn report_malformed(&self, reason: &str) -> TemplateError {
        TemplateError::Malformed {
            template: self.template_text(),
            reason: ReasonText::from(reason),
        }
    }

    /// Reads a variable name after `{`, through its `}`.
    fn read_variable(&mut self) -> Result<(), TemplateError> {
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
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-');
        if valid {
            self.flush_literal();
            let Ok(var) = name.parse::<TemplateVar>();
            self.parts.push(TemplatePart::Var(var));
            Ok(())
        } else {
            let text = format!(
                "`{name}` is not a variable name; \
                 use letters, digits, `_` and `-`"
            );
            Err(self.report_malformed(&text))
        }
    }

    /// Reads one character, or one variable.
    fn read_char(&mut self, c: char) -> Result<(), TemplateError> {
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
    type Err = TemplateError;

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
