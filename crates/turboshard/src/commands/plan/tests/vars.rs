//! A template's variables must come from the `vars` input.

use bolero::check;

use super::support::{CONFIG, Case, Failure, Setup, Workspace};
use crate::commands::PlanCommandError;

#[test]
fn a_template_variable_the_vars_input_lacks_fails_the_plan_as_missing() {
    check!().exhaustive().with_type::<bool>().for_each(|given| {
        let case = Case::open(&Workspace::single())?;
        let config = format!("{CONFIG}env: {{ X: '{{spot}}' }}\n");
        case.write(".github/turboshard.yml", &config)?;
        let vars = if *given { "spot=on" } else { "" };
        let failure = case.attempt(&Setup::run(1).input("vars", vars))?.err();
        let missing =
            matches!(failure, Some(PlanCommandError::MissingVars { .. }));
        assert_eq!(missing, !*given, "{failure:?}");
        assert_eq!(failure.is_none(), *given, "{failure:?}");
        Ok::<(), Failure>(())
    });
}
