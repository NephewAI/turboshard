//! Doc comments from descriptions.

use serde_json::Value;

/// The first paragraph of a description, as doc comment lines.
pub(super) struct DocComment(pub(super) String);

impl DocComment {
    /// The description's first paragraph.
    pub(super) fn from_description(schema: &Value) -> Self {
        let text = schema.get("description").and_then(Value::as_str);
        let first = text.and_then(|text| text.split("\n\n").next());
        Self(first.unwrap_or_default().to_owned())
    }

    /// The lines, each as a doc comment at an indent.
    pub(super) fn render_doc_lines(&self, indent: &str) -> String {
        let mut text = String::new();
        for line in self.0.lines() {
            text.push_str(indent);
            text.push_str("/// ");
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}
