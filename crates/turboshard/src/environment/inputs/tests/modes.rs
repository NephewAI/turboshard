//! An input that names a variant.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use crate::environment::inputs::{InputError, InputName, InputValue, Inputs};

/// A choice of two.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
enum Mode {
    /// The quick one.
    Fast,
    /// The other.
    Slow,
}

/// An input holding a variant.
#[derive(Deserialize)]
struct Chosen {
    /// The variant.
    mode: Mode,
}

#[test]
fn an_enum_input_reads_its_variants_and_else_lists_them() {
    check!()
        .with_type::<(Mode, String)>()
        .for_each(|(mode, other)| {
            let text = match mode {
                Mode::Fast => "fast",
                Mode::Slow => "slow",
            };
            let parse = |text: &str| {
                let pairs = [(InputName::from("mode"), InputValue::from(text))];
                let inputs: Inputs = pairs.into_iter().collect();
                inputs.parse_into::<Chosen>()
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
