//! Checks that every variable and capability a template names is defined.

use crate::names::InputText;
use crate::plan_error::PlanError;
use crate::prepared_request::PreparedRequest;
use crate::runner_pool::RunsOn;
use crate::shard_template::{ShardTemplate, TemplateError, TemplateVar};

impl PreparedRequest<'_> {
    /// Every template the config holds: env, overlays and pool labels.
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

    /// Fails when a template names a variable or capability nothing defines.
    pub(in crate::prepared_request) fn check_variables(
        &self,
    ) -> Result<(), PlanError> {
        self.list_templates()
            .flat_map(|template| {
                template.named_variables().map(move |var| (template, var))
            })
            .find_map(|(template, var)| self.find_unknown(template, var))
            .map_or(Ok(()), |error| Err(error.into()))
    }

    /// The error for a variable the config does not define, if it is one.
    fn find_unknown(
        &self,
        template: &ShardTemplate,
        var: &TemplateVar,
    ) -> Option<TemplateError> {
        let vars = &self.request.vars;
        match var {
            TemplateVar::User(name) if !vars.contains_key(name) => {
                Some(TemplateError::Unknown {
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
                Some(TemplateError::UnknownCapability {
                    template: InputText(template.to_string()),
                    name: name.clone(),
                })
            }
            _ => None,
        }
    }
}
