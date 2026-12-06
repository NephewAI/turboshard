//! A template's JSON schema: a string.

use super::ShardTemplate;
use schemars::JsonSchema;

impl JsonSchema for ShardTemplate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Template".into()
    }

    fn json_schema(
        generator: &mut schemars::SchemaGenerator,
    ) -> schemars::Schema {
        String::json_schema(generator)
    }
}
