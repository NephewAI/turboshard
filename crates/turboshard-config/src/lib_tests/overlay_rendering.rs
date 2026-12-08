//! The property that overlays render their task ids and fail on a word that is
//! not a task id.

use bolero::check;
use turboshard_plan::{PlanError, RunContext, TemplateVars, VarValue};

use super::helpers::config_cases::CaseError;
use crate::RawConfig;

#[test]
fn overlays_render_or_fail_on_a_word_that_is_no_task_id() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let Some(loaded) = raw.load_case()? else {
            return Ok(());
        };
        let Some(profile) = raw.profiles.keys().next() else {
            return Ok(());
        };
        let selected = loaded.config.select_profile(profile, None)?;
        let vars: TemplateVars = loaded
            .config
            .user_variables()
            .into_iter()
            .map(|name| (name, VarValue::from("a#b")))
            .collect();
        match selected.render_overlays(&vars, &RunContext::default()) {
            Ok(rendered) => assert_eq!(rendered.len(), raw.overlays.len()),
            Err(error) => {
                assert!(matches!(error, PlanError::BadTaskId { .. }));
            }
        }
        Ok::<(), CaseError>(())
    });
}
