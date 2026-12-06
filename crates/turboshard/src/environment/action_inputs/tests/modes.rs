//! An input that names a variant.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use crate::environment::action_inputs::{ActionInputs, InputError};

/// A choice of two.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
enum InputMode {
    /// The quick one.
    Fast,
    /// The other.
    Slow,
}

/// An input holding a variant.
#[derive(Deserialize)]
struct ModeInput {
    /// The variant.
    mode: InputMode,
}

#[test]
fn an_enum_input_reads_its_variants_and_else_lists_them() {
    check!()
        .with_type::<(InputMode, String)>()
        .for_each(|(mode, other)| {
            let text = match mode {
                InputMode::Fast => "fast",
                InputMode::Slow => "slow",
            };
            let parse = |text: &str| {
                let pairs = [(String::from("mode"), String::from(text))];
                let inputs: ActionInputs = pairs.into_iter().collect();
                inputs.parse_into::<ModeInput>()
            };
            assert_eq!(parse(text).map(|chosen| chosen.mode).ok(), Some(*mode));
            let known = ["fast", "slow"].contains(&other.as_str());
            let parsed = parse(other);
            assert_eq!(parsed.is_ok(), known);
            assert!(
                known
                    || matches!(
                        parsed,
                        Err(InputError::Invalid(ref error))
                            if error.to_string().contains("unknown variant")
                                || error.to_string().contains("missing value")
                    )
            );
        });
}
