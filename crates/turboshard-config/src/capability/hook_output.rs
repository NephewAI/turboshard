//! The reference to one output of a plan hook, as `token-from` writes it.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use turboshard_plan::CapName;

/// # Hook Output Reference
///
/// Names one output of a plan hook, written `<hook>.<output>`.
///
/// # Examples
///
/// ```
/// use turboshard_config::HookOutput;
///
/// let token: HookOutput = "queue.token".parse().unwrap();
/// assert_eq!(token.to_string(), "queue.token");
/// assert!("queue".parse::<HookOutput>().is_err());
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    TypeGenerator,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
pub struct HookOutput {
    /// The key of the hook under `plan-hooks`.
    pub hook: CapName,
    /// The name of the output that the hook's steps write.
    #[generator(crate::generated_text::generate_text())]
    pub output: String,
}

/// # Hook Output Reference Error
///
/// The reason a `token-from` value is not `<hook>.<output>`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{given}` isn't `<hook>.<output>`; name the hook and its output")]
pub struct HookOutputError {
    /// The value as the file wrote it.
    given: String,
}

impl FromStr for HookOutput {
    type Err = HookOutputError;

    fn from_str(text: &str) -> Result<Self, HookOutputError> {
        let named = text
            .split_once('.')
            .filter(|(hook, output)| !hook.is_empty() && !output.is_empty());
        named
            .map(|(hook, output)| Self {
                hook: CapName(hook.to_owned()),
                output: output.to_owned(),
            })
            .ok_or_else(|| HookOutputError {
                given: text.to_owned(),
            })
    }
}

impl fmt::Display for HookOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.hook, self.output)
    }
}

impl JsonSchema for HookOutput {
    fn schema_name() -> Cow<'static, str> {
        "HookOutput".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "`<hook>.<output>`: an output of a plan hook",
            "pattern": "^[^.]+\\..+$"
        })
    }
}
