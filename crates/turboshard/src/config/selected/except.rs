//! The task ids an overlay skips, as a template renders them.

use turboshard_plan::{
    InputText, ShardTemplate, TaskKey, TemplateContext, TemplateError,
};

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

    /// A rendered template's words, each a task id or an error.
    fn split(
        template: &ShardTemplate,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        let rendered = template.render_shard(context)?;
        rendered
            .0
            .split_whitespace()
            .map(|word| {
                word.parse().map_err(|_| TemplateError::BadTaskId {
                    template: InputText(template.to_string()),
                    word: InputText::from(word),
                })
            })
            .collect()
    }
}
