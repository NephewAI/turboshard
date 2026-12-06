use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::{SetupStep, StepId, StepInput};

/// A key that picks what a step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum StepKey {
    Uses,
    With,
    Run,
    Shell,
}

impl StepKey {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Uses => "uses: $/a",
            Self::With => "with: { a: b }",
            Self::Run => "run: x",
            Self::Shell => "shell: bash",
        }
    }
}

#[test]
fn a_step_is_exactly_one_of_uses_and_run_with_only_its_own_keys() {
    check!().with_type::<BTreeSet<StepKey>>().for_each(|keys| {
        let yaml: Vec<_> = keys.iter().map(|key| key.expected_line()).collect();
        let parsed = serde_yaml_ng::from_str::<SetupStep>(&yaml.join("\n"));
        let uses = keys.contains(&StepKey::Uses);
        let run = keys.contains(&StepKey::Run);
        let strays = (uses && keys.contains(&StepKey::Shell))
            || (run && keys.contains(&StepKey::With));
        assert_eq!(parsed.is_ok(), uses != run && !strays, "{yaml:?}");
        if let Err(error) = parsed {
            let said = error.to_string();
            assert!(
                said.contains("`uses`")
                    || said.contains("`run`")
                    || said.contains("`with`")
                    || said.contains("`shell`")
            );
        }
    });
}

#[test]
fn a_step_name_keeps_the_text_it_was_made_from() {
    check!().with_type::<String>().for_each(|text| {
        let id = StepId::from(text.as_str());
        let input = StepInput::from(text.as_str());
        assert_eq!(id, StepId::from(text.clone()));
        assert_eq!(input, StepInput::from(text.clone()));
        assert_eq!((id.to_string(), input.0), (text.clone(), text.clone()));
    });
}
