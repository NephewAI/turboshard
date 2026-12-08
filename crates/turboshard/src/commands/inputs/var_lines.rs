//! The `vars` and `explain` inputs, parsed from lines of text into typed
//! values.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};
use serde::de;
use serde::{Deserialize, Deserializer};
use turboshard_plan::{TaskKey, TemplateVariable, TemplateVars, VarValue};

/// # Template Variable Lines
///
/// The `vars` input: one `key=value` template variable per line, such as
/// `spot=on`.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct VarLines(
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub  TemplateVars,
);

/// # Explained Task Ids
///
/// The `explain` input: task ids separated by white space, whose placement the
/// log explains.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TaskIds(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<TaskKey>,
);

/// # Variable Line Error
///
/// A line of the `vars` input that is not in `key=value` form.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "line {line} of `vars` is `{text}`, which isn't `key=value`; \
     write one variable per line, as `spot=on`"
)]
pub struct VarsError {
    /// The number of the offending line, counted from 1.
    pub line: LineNumber,
    /// The text of the offending line.
    pub text: VarValue,
}

/// # Input Line Number
///
/// The position of a line within a multi-line input, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineNumber(pub usize);

impl fmt::Display for LineNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for VarLines {
    type Err = VarsError;

    /// Reads `key=value` lines; blank lines are skipped and a value may be
    /// empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::VarLines;
    ///
    /// let spot = String::from("spot=on\n\nsha=\n");
    /// let vars = spot.parse::<VarLines>().unwrap();
    /// assert_eq!(vars.0.len(), 2);
    /// let bad =
    ///     "a=b\nspot".parse::<VarLines>().unwrap_err();
    /// assert_eq!(bad.line.to_string(), "2");
    /// ```
    fn from_str(text: &str) -> Result<Self, VarsError> {
        let mut vars = TemplateVars::new();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let (key, value) =
                line.split_once('=').ok_or_else(|| VarsError {
                    line: LineNumber(index.saturating_add(1)),
                    text: VarValue::from(line),
                })?;
            vars.insert(
                TemplateVariable::from(key.trim()),
                VarValue::from(value.trim_end_matches('\r')),
            );
        }
        Ok(Self(vars))
    }
}

impl<'de> Deserialize<'de> for VarLines {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        text.parse::<Self>().map_err(de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for TaskIds {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        let ids: Result<Vec<TaskKey>, _> =
            text.split_whitespace().map(str::parse).collect();
        ids.map(Self).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod var_lines_tests;
