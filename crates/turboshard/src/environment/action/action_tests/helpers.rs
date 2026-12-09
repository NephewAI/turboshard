//! The helpers that the tests of this module share.

use serde_json::Value;
use std::path::Path;

/// The path of the action directory in the source tree.
pub const ACTION_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../action");

/// The parsed generated `action.yml` file.
pub struct PublishedAction(pub Value);

impl PublishedAction {
    /// Parses the generated `action.yml` file into a YAML value.
    pub fn read_action_yml() -> Self {
        let text = Self::read_action_text();
        Self(serde_saphyr::from_str(&text).expect("a YAML action.yml"))
    }

    /// Returns the text of the generated `action.yml` file.
    pub fn read_action_text() -> String {
        std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))
            .expect("an action.yml")
    }

    /// Returns the names that are listed under `section` of the parsed file.
    pub fn read_names_under(&self, section: &str) -> Vec<String> {
        let mapping = self.0.get(section).and_then(Value::as_object);
        let keys = mapping.into_iter().flat_map(|m| m.keys());
        keys.cloned().collect()
    }
}
