//! This module builds the setups and local actions that a defect is made of.

use std::io;

use super::SetupDefect;
use crate::SetupRecipe;
use crate::lib_tests::helpers::scratch_repository::test_repo::TestRepo;

/// A step that passes.
const GOOD_STEP: &str = "- id: good1\n  shell: bash\n  run: true\n";

const GOOD_ACTION: &str = concat!(
    "name: good\ninputs:\n  x:\n    default: ${{ github.sha }}\n",
    "runs:\n  using: composite\n  steps:\n    - shell: bash\n",
    "      run: echo ${{ inputs.x }}\n",
    "    - uses: actions/cache@v4\n"
);

const RUNTIME_ACTIONS: [(&str, &str); 3] = [
    ("dockerized", "docker\n  image: Dockerfile"),
    ("python", "python\n  main: x.py"),
    ("old", "node16\n  main: x.js"),
];

impl SetupDefect {
    /// Writes the repository's local actions and the setups `good` and `bad`.
    pub(in super::super::super) fn write_setup_recipes(
        self,
        repo: &TestRepo,
    ) -> io::Result<Vec<SetupRecipe>> {
        repo.write_file(".github/actions/good/action.yml", GOOD_ACTION)?;
        RUNTIME_ACTIONS.into_iter().try_for_each(|(dir, using)| {
            repo.write_file(
                &format!(".github/actions/{dir}/action.yml"),
                &format!("name: x\nruns:\n  using: {using}\n"),
            )
        })?;
        let good = SetupRecipe::from_steps_yaml("good", GOOD_STEP);
        let bad = SetupRecipe::from_steps_yaml("bad", &self.render_step_yaml());
        Ok(match self {
            Self::UnknownAfter => vec![good, bad.with_waits_after(&["ghost"])],
            Self::SetupCycle => vec![
                good.with_waits_after(&["bad"]),
                bad.with_waits_after(&["good"]),
            ],
            Self::DuplicateCapability => vec![
                good,
                SetupRecipe::from_steps_yaml("good", &self.render_step_yaml()),
            ],
            _ => vec![good, bad],
        })
    }
}
