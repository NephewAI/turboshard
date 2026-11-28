//! Runs that can't finish, and the exit each takes.

use std::fs;

use bolero_generator::TypeGenerator;

use super::hosted::{Hosting, Variables};
use super::{CaseError, Checkout, Event, Need, Scenarios};
use crate::commands::tests::support::mock::Case;
use crate::environment::{VarName, VarValue};
use crate::exit::{Exit, Failure};

/// A way the run can't finish.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Broken {
    /// The config isn't YAML.
    Config,
    /// turbo.json isn't JSON.
    TurboJson,
    /// The runner's output file is in a directory that isn't there.
    Output,
    /// `.turboshard` is a file, so the scratch directory can't be made.
    Scratch,
    /// `.turboshard/failed.ndjson` is a directory, so no list can be written.
    FailedList,
}

impl Broken {
    /// The exit the run takes.
    const fn exit(self) -> Exit {
        match self {
            Self::Config => Exit::Config,
            Self::TurboJson => Exit::Turbo,
            Self::Output | Self::Scratch | Self::FailedList => Exit::Other,
        }
    }

    /// Breaks the checkout, and gives the variables the run needs for it.
    fn spoil(
        self,
        checkout: &Checkout,
        case: Case,
    ) -> Result<Variables, CaseError> {
        let root = checkout.root();
        let hosting = Hosting(case);
        match self {
            Self::Config => {
                fs::write(root.join(".github/turboshard.yml"), "version: [")?;
            }
            Self::TurboJson => fs::write(root.join("turbo.json"), "{")?,
            Self::Output => {
                let mut vars = hosting.variables(checkout, Event::Unlisted);
                let nowhere = root.join("nowhere/output");
                let nowhere = VarValue::from(nowhere.display().to_string());
                vars.push((VarName::from("GITHUB_OUTPUT"), nowhere));
                return Ok(vars);
            }
            Self::Scratch => fs::write(root.join(".turboshard"), "a file")?,
            Self::FailedList => {
                fs::create_dir_all(root.join(".turboshard/failed.ndjson"))?;
            }
        }
        Ok(Vec::new())
    }
}

impl Scenarios<'_> {
    /// Runs with `broken` in the way; the run fails with its documented exit.
    pub(crate) fn broken(&self, broken: Broken) -> Result<(), CaseError> {
        let repo = self.0.passing().needing(|_| Need::Nothing);
        let case = Case::open();
        let written = repo.write(case)?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        let more = broken.spoil(&checkout, case)?;
        let failure = checkout.run_with(&written, &entry, more)?.err();
        let exit = failure.as_ref().map(Failure::exit);
        assert_eq!(exit, Some(broken.exit()), "{failure:?}");
        Ok(())
    }
}
