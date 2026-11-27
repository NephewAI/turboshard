//! The fault the test suite injects.

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::var::Var;
use super::vars::Vars;
use super::{EnvironmentError, Expected};

/// A fault the tests inject through `TURBOSHARD_TEST_FAULT`, never an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Fault {
    /// No fault, as in every real run.
    None,
    /// A panic after logging is up.
    Panic,
}

impl Fault {
    /// Causes the fault, if any: a real panic out of std, a radix past 36.
    pub fn inject(self) {
        match self {
            Self::None => {}
            Self::Panic => {
                let digit = char::from_digit(0, u32::MAX);
                tracing::debug!(?digit, "the fault that should have panicked");
            }
        }
    }

    /// The injected fault, if `TURBOSHARD_TEST_FAULT` names one.
    pub(super) fn read(vars: &Vars) -> Result<Self, EnvironmentError> {
        Ok(vars.parsed(Var::TEST_FAULT)?.unwrap_or(Self::None))
    }
}

impl FromStr for Fault {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "panic" => Ok(Self::Panic),
            _ => Err(Expected("panic")),
        }
    }
}

#[cfg(test)]
mod tests;
