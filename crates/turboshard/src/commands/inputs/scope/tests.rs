//! Properties of how the scope input picks the run.

use bolero::check;
use turboshard_plan::{SelectRun, SelectSettings};

use super::super::{PlanInputs, ScopeInput};

#[test]
fn a_scope_input_replaces_the_config_run_and_none_keeps_it() {
    check!().with_type::<(PlanInputs, SelectRun)>().for_each(
        |(plan, config)| {
            let expected = match plan.scope {
                None => *config,
                Some(ScopeInput::All) => SelectRun::All,
                Some(ScopeInput::Affected) => SelectRun::Affected,
            };
            assert_eq!(plan.pick_run(*config), expected);
        },
    );
}

#[test]
fn the_scope_input_picks_the_run_of_a_selection_and_keeps_the_rest() {
    check!()
        .with_type::<(PlanInputs, SelectSettings)>()
        .for_each(|(plan, settings)| {
            let wanted = SelectSettings {
                run: plan.pick_run(settings.run),
                ..*settings
            };
            assert_eq!(plan.with_scope(*settings), wanted);
        });
}
