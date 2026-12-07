//! Validation that every variable and capability a template names is defined.

use crate::error::PlanError;
use crate::names::InputText;
use crate::request::prepared::PreparedRequest;
use crate::runners::pool::RunsOn;
use crate::shards::template::{ShardTemplate, TemplateVar};

impl PreparedRequest<'_> {
    /// Lists every template in the config: the run-wide env, the overlays and
    /// the pool labels.
    fn list_templates(&self) -> impl Iterator<Item = &ShardTemplate> {
        let request = self.request;
        let overlays = request.overlays.values();
        let overlays =
            overlays.flat_map(|o| o.when.iter().chain(o.set.values()));
        let labels =
            request.pools.iter().filter_map(|pool| match &pool.runs_on {
                RunsOn::Label(template) => Some(template),
                RunsOn::Labels(_) | RunsOn::Group(_) => None,
            });
        request.env.values().chain(overlays).chain(labels)
    }

    /// Fails when a template names a variable or a capability that nothing
    /// defines.
    pub(in crate::request::prepared) fn check_variables(
        &self,
    ) -> Result<(), PlanError> {
        self.list_templates()
            .flat_map(|template| {
                template.named_variables().map(move |var| (template, var))
            })
            .find_map(|(template, var)| self.find_unknown(template, var))
            .map_or(Ok(()), Err)
    }

    /// Returns the error for a variable that the config does not define, or
    /// `None` when it does.
    fn find_unknown(
        &self,
        template: &ShardTemplate,
        var: &TemplateVar,
    ) -> Option<PlanError> {
        let vars = &self.request.vars;
        match var {
            TemplateVar::User(name) if !vars.contains_key(name) => {
                Some(PlanError::UnknownVariable {
                    template: InputText(template.to_string()),
                    name: name.clone(),
                })
            }
            TemplateVar::Needs(name) | TemplateVar::Has(name)
                if self
                    .request
                    .capabilities
                    .capability_kind(name)
                    .is_none() =>
            {
                Some(PlanError::UnknownTemplateCapability {
                    template: InputText(template.to_string()),
                    name: name.clone(),
                })
            }
            _ => None,
        }
    }
}
