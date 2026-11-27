//! Shared by the action's properties.

use std::path::Path;

use serde_yaml_ng::Value;

/// The action directory in the source tree.
pub const ACTION_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../action");

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// A file couldn't be read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The YAML didn't parse.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
}

/// The generated action.yml.
pub struct Published(pub Value);

impl Published {
    /// Parses the generated file.
    pub fn read() -> Result<Self, CaseError> {
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        Ok(Self(serde_yaml_ng::from_str(&text)?))
    }

    /// The text at `section.name.field`.
    pub fn text(
        &self,
        section: &str,
        name: &str,
        field: &str,
    ) -> Option<String> {
        let found = self.0.get(section)?.get(name)?.get(field)?;
        found.as_str().map(str::to_owned)
    }

    /// The names under `section`.
    pub fn names(&self, section: &str) -> Vec<String> {
        let mapping = self.0.get(section).and_then(Value::as_mapping);
        let keys = mapping.into_iter().flat_map(|m| m.keys());
        keys.filter_map(Value::as_str).map(str::to_owned).collect()
    }

    /// The step with this id.
    pub fn step(&self, id: &str) -> Option<&Value> {
        let steps = self.0.get("runs")?.get("steps")?.as_sequence()?;
        steps
            .iter()
            .find(|step| step.get("id").and_then(Value::as_str) == Some(id))
    }
}
