//! Reading the action's inputs from the variables, in tests and in production.

use super::action::Action;
use super::vars::Vars;
use super::{InputName, InputValue, Inputs, VarName};

impl std::fmt::Debug for Action {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl Action {
    /// The inputs' names, hyphens kept, from the struct's fields.
    fn input_names() -> impl Iterator<Item = InputName> {
        Self::INPUT_FIELDS
            .iter()
            .map(|field| InputName::from(field.replace('_', "-")))
    }

    /// The variable that carries an input, as the runner names it.
    fn variable(input: &InputName) -> VarName {
        VarName::from(format!("INPUT_{}", input.as_ref().to_uppercase()))
    }

    /// Every variable that carries an input.
    pub(super) fn variable_names() -> impl Iterator<Item = VarName> {
        Self::input_names().map(|input| Self::variable(&input))
    }

    /// Every input set in its variable; the runner sets them all.
    pub(super) fn read(vars: &Vars) -> Inputs {
        let read = |input: InputName| {
            let value = vars.get(Self::variable(&input))?;
            Some((input, InputValue::from(value.to_string())))
        };
        Self::input_names().filter_map(read).collect()
    }
}
