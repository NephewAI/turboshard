//! Reading the action's inputs from the variables, in tests and in production.

use super::Inputs;
use super::action::Action;
use super::vars::Vars;

impl std::fmt::Debug for Action {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl Action {
    /// The inputs' names, hyphens kept, from the struct's fields.
    fn input_names() -> impl Iterator<Item = String> {
        Self::INPUT_FIELDS
            .iter()
            .map(|field| field.replace('_', "-"))
    }

    /// The variable that carries an input, as the runner names it.
    fn variable(input: &str) -> String {
        format!("INPUT_{}", input.to_uppercase())
    }

    /// Every variable that carries an input.
    pub(super) fn variable_names() -> impl Iterator<Item = String> {
        Self::input_names().map(|input| Self::variable(&input))
    }

    /// Every input set in its variable; the runner sets them all.
    pub(super) fn read(vars: &Vars) -> Inputs {
        let read = |input: String| {
            let value = vars.get(Self::variable(&input))?;
            Some((input, value.clone()))
        };
        Self::input_names().filter_map(read).collect()
    }
}
