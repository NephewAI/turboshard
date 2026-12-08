//! The properties of the user variables that templates name and of the task ids
//! that an overlay skips.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::json;
use turboshard_plan::{
    OverlayName, ProfileName, RunContext, TaskKey, TemplateVariable,
    TemplateVars, VarValue,
};

use super::helpers::config_cases::CaseError;
use crate::RawConfig;

/// The names of user variables, one for each place in a config where a template
/// can use one.
#[derive(Debug, TypeGenerator)]
struct UserVariableSpots {
    /// The variable in an `env` template.
    #[generator(crate::generated_text::generate_text())]
    env: String,
    /// The variable in an overlay's `when`.
    #[generator(crate::generated_text::generate_text())]
    when: String,
    /// The variable in an overlay's `except`.
    #[generator(crate::generated_text::generate_text())]
    except: String,
    /// The variable in an overlay's `set`.
    #[generator(crate::generated_text::generate_text())]
    set: String,
    /// The variable in a pool's `runs-on`.
    #[generator(crate::generated_text::generate_text())]
    runs_on: String,
}

impl UserVariableSpots {
    /// Returns every variable name, in the order of the places in the config.
    fn spot_names(&self) -> [&String; 5] {
        [
            &self.env,
            &self.when,
            &self.except,
            &self.set,
            &self.runs_on,
        ]
    }
}

#[test]
fn a_config_names_every_user_variable_its_templates_hold() {
    check!().with_type::<UserVariableSpots>().for_each(|spots| {
        let config = json!({
            "tasks": ["build"],
            "env": { "E": format!("{{{}}}", spots.env) },
            "pools": {
                "a": { "runs-on": format!("x-{{{}}}", spots.runs_on) }
            },
            "overlays": {
                "o": {
                    "when": format!("{{{}}}", spots.when),
                    "except": format!("{{{}}}", spots.except),
                    "set": { "S": format!("{{{}}}", spots.set) }
                }
            }
        });
        let loaded = serde_json::from_value::<RawConfig>(config)?
            .load_case()?
            .ok_or(CaseError::Missing)?;
        let want: BTreeSet<TemplateVariable> = spots
            .spot_names()
            .into_iter()
            .map(|name| TemplateVariable::from(name.as_str()))
            .collect();
        assert_eq!(loaded.config.user_variables(), want);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_overlay_skips_the_ids_it_lists_or_renders_from_its_template() {
    check!().with_type::<Vec<TaskKey>>().for_each(|ids| {
        let config = json!({
            "tasks": ["build"],
            "pools": { "a": { "runs-on": "x" } },
            "overlays": {
                "i": { "except": serde_json::to_value(ids)? },
                "t": { "except": "{skip}" }
            }
        });
        let loaded = serde_json::from_value::<RawConfig>(config)?
            .load_case()?
            .ok_or(CaseError::Missing)?;
        let selected = loaded
            .config
            .select_profile(&ProfileName::from("default"), None)?;
        let words: Vec<String> = ids.iter().map(ToString::to_string).collect();
        let skip = VarValue::from(words.join(" ").as_str());
        let vars = TemplateVars::from([(TemplateVariable::from("skip"), skip)]);
        let rendered =
            selected.render_overlays(&vars, &RunContext::default())?;
        let except = |name| {
            rendered
                .get(&OverlayName::from(name))
                .map(|o| o.except.clone())
        };
        assert_eq!(except("i"), Some(ids.clone()));
        assert_eq!(except("t"), Some(ids.clone()));
        Ok::<(), CaseError>(())
    });
}
