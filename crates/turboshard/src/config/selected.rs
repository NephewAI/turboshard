//! A config, for one profile: what the planner and the fleet probes take.

use std::collections::BTreeMap;

use turboshard_plan::{
    Capabilities, EnvTemplates, JobGroup, Max, Overlay, OverlayName, Overlays,
    PoolName, RunContext, Selection, ShardIndex, ShardProfile, TemplateContext,
    TemplateError, Units, Vars, Weights,
};

mod except;
mod pool;
mod profile;

pub use pool::FleetProbe;

/// What the planner takes from the config, for one profile.
#[derive(Debug, Clone, PartialEq)]
pub struct Selected {
    /// The profile's pools, in config order.
    pub pools: Vec<turboshard_plan::Pool>,
    /// What a task can need.
    pub capabilities: Capabilities,
    /// Which tasks stay.
    pub selection: Selection,
    /// Durations for tasks the remote cache has none for.
    pub weights: Weights,
    /// Which tasks share a shard.
    pub units: Units,
    /// Environment for every task in a shard.
    pub env: EnvTemplates,
    /// The most runners one run starts, the input's or the config's.
    pub max: Option<Max>,
    /// The profile's fixed fleets.
    pub probes: Vec<FleetProbe>,
    /// Overlays as written, their `except` possibly still a template.
    overlays: BTreeMap<OverlayName, crate::config::model::Overlay>,
}

impl Selected {
    /// The overlays, each `except` template filled from the run and its `vars`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::{ProfileName, RunContext, Vars};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: x } }\n\
    ///             overlays: { n: { except: '{skip}' } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded = Loaded::parse(&"c.yml".into(), text).unwrap();
    /// let default = ProfileName::from("default");
    /// let selected = loaded.config.select(&default, None).unwrap();
    /// // `skip` is a user variable, so it must come in `vars`.
    /// let run = RunContext::default();
    /// assert!(selected.overlays(&Vars::new(), &run).is_err());
    ///
    /// // A rendered word that is no `package#task` fails too.
    /// let mut vars = Vars::new();
    /// vars.insert("skip".into(), "web#test lint".into());
    /// let error = selected.overlays(&vars, &run).unwrap_err();
    /// assert!(error.to_string().contains("`lint`"));
    /// vars.insert("skip".into(), "web#test api#build".into());
    /// assert!(selected.overlays(&vars, &run).is_ok());
    /// ```
    pub fn overlays(
        &self,
        vars: &Vars,
        run: &RunContext,
    ) -> Result<Overlays, TemplateError> {
        let group = JobGroup::default();
        let pool = PoolName::default();
        let profile = ShardProfile::default();
        let context = TemplateContext {
            run,
            vars,
            group: &group,
            pool: &pool,
            index: ShardIndex(1),
            profile: &profile,
        };
        self.overlays
            .iter()
            .map(|(name, overlay)| {
                let except = overlay.except.ids(&context)?;
                Ok((
                    name.clone(),
                    Overlay {
                        when: overlay.when.clone(),
                        except,
                        set: overlay.set.clone(),
                    },
                ))
            })
            .collect()
    }
}
