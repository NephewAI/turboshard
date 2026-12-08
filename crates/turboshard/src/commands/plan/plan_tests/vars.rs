//! Properties of the rule that every template variable must come from the
//! `vars` input.

use bolero::check;

use super::helpers::plan_workspaces::{
    CONFIG, Failure, PlanCase, PlanSetup, PlanWorkspace,
};

#[test]
fn a_template_variable_the_vars_input_lacks_fails_the_plan_as_missing() {
    check!().exhaustive().with_type::<bool>().for_each(|given| {
        let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
        let config = format!("{CONFIG}env: {{ X: '{{spot}}' }}\n");
        case.write(".github/turboshard.yml", &config)?;
        let vars = if *given { "spot=on" } else { "" };
        let failure = case
            .attempt_plan(&PlanSetup::for_run(1).with_input("vars", vars))?
            .err();
        assert_eq!(failure.is_some(), !*given, "{failure:?}");
        assert!(
            failure
                .iter()
                .all(|failed| failed.report.to_string().contains("spot"))
        );
        Ok::<(), Failure>(())
    });
}
