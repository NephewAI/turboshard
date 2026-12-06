//! Reading the action's inputs from the variables, in tests and in production.

use super::ActionInputs;
use super::action::DeclaredAction;
use super::captured_vars::CapturedVars;

impl std::fmt::Debug for DeclaredAction {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl DeclaredAction {
    /// The inputs' names, hyphens kept, from the struct's fields.
    fn input_names() -> impl Iterator<Item = String> {
        Self::INPUT_FIELDS
            .iter()
            .map(|field| field.replace('_', "-"))
    }

    /// Every variable that carries an input, as the runner names it.
    pub(super) fn variable_names() -> impl Iterator<Item = String> {
        Self::input_names()
            .map(|input| format!("INPUT_{}", input.to_uppercase()))
    }

    /// Every input set in its variable; the runner sets them all.
    pub(super) fn read_from_vars(vars: &CapturedVars) -> ActionInputs {
        let named = Self::input_names().zip(Self::variable_names());
        let read = |(input, variable): (String, String)| {
            Some((input, vars.get_value(variable)?.clone()))
        };
        named.filter_map(read).collect()
    }
}
