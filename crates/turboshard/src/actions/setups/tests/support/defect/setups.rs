//! The setups and local actions a defect is built from.

use std::io;

use super::Defect;
use crate::actions::setups::Setup;
use crate::actions::setups::tests::support::repo::Repo;

impl Defect {
    /// The repository's local actions and the setups `good` and `bad`.
    pub(in super::super::super) fn setups(
        self,
        repo: &Repo,
    ) -> io::Result<Vec<Setup>> {
        repo.write(
            ".github/actions/good/action.yml",
            concat!(
                "name: good\ninputs:\n  x:\n    default: ${{ github.sha }}\n",
                "runs:\n  using: composite\n  steps:\n    - shell: bash\n",
                "      run: echo ${{ inputs.x }}\n",
                "    - uses: actions/cache@v4\n"
            ),
        )?;
        let runtimes = [
            ("dockerized", "docker\n  image: Dockerfile"),
            ("python", "python\n  main: x.py"),
            ("old", "node16\n  main: x.js"),
        ];
        for (dir, using) in runtimes {
            let path = format!(".github/actions/{dir}/action.yml");
            repo.write(&path, &format!("name: x\nruns:\n  using: {using}\n"))?;
        }
        let good =
            Setup::steps("good", "- id: good1\n  shell: bash\n  run: true\n");
        let bad = Setup::steps("bad", &self.step());
        Ok(match self {
            Self::UnknownAfter => vec![good, bad.after(&["ghost"])],
            Self::Cycle => vec![good.after(&["bad"]), bad.after(&["good"])],
            Self::DuplicateCapability => {
                vec![good, Setup::steps("good", &self.step())]
            }
            _ => vec![good, bad],
        })
    }
}
