//! Reading a template's text into parts.

use std::str::FromStr;

use super::{Part, Template, TemplateError, Var};
use crate::names::{InputText, TemplateText};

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
