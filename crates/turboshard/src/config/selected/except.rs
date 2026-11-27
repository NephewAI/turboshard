//! The task ids an overlay skips, as a template renders them.

use turboshard_plan::{TaskKey, Template, TemplateContext, TemplateError};

use crate::config::model::Except;

impl Except {
    /// The task ids: as listed, or a template's rendering split on whitespace.
    pub(super) fn ids(
        &self,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        match self {
            Self::Ids(ids) => Ok(ids.clone()),
            Self::Template(template) => Self::split(template, context),
        }
    }

    /// A rendered template's words that are task ids.
    fn split(
        template: &Template,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        let rendered = template.render(context)?;
        Ok(rendered
            .0
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect())
    }
}
