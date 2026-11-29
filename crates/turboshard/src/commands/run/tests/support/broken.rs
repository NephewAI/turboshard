//! Runs that can't finish.

use std::fs;

use bolero_generator::TypeGenerator;

use super::hosted::{Hosting, Variables};
use super::{CaseError, Checkout, Event, Need, Scenarios};
use crate::commands::tests::support::mock::MockCase;

/// A way the run can't finish.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Broken {
    /// The config isn't YAML.
    Config,
    /// turbo.json isn't JSON.
    TurboJson,
    /// The runner's output file is in a directory that isn't there.
    Output,
    /// The event file isn't JSON.
    Event,
}

impl Broken {
    /// Breaks the checkout, and gives the variables the run needs for it.
    fn spoil(
        self,
        checkout: &Checkout,
        case: MockCase,
    ) -> Result<Variables, CaseError> {
        let root = checkout.root();
        let mut vars = Hosting(case).variables(checkout, Event::Unlisted);
        match self {
            Self::Config => {
                fs::write(root.join(".github/turboshard.yml"), "version: [")?;
            }
            Self::TurboJson => fs::write(root.join("turbo.json"), "{")?,
            Self::Output => {
                let nowhere = root.join("nowhere/output");
                let nowhere = nowhere.display().to_string();
                vars.push((String::from("GITHUB_OUTPUT"), nowhere));
            }
            Self::Event => {
                let path = root.join("event.json");
                fs::write(&path, "{")?;
                let path = path.display().to_string();
                vars.push((String::from("GITHUB_EVENT_PATH"), path));
            }
        }
        Ok(vars)
    }
}

impl Scenarios<'_> {
    /// Runs with `broken` in the way; the run fails.
    pub(crate) fn broken(&self, broken: Broken) -> Result<(), CaseError> {
        let repo = self.0.passing().needing(|_| Need::Nothing);
        let case = MockCase::open_mock_case();
        let written = repo.write(case)?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        let more = broken.spoil(&checkout, case)?;
        let failure = checkout.run_with(&written, &entry, more)?.err();
        assert!(failure.is_some());
        Ok(())
    }
}
