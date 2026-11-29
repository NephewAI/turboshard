//! A run step and a node action seeing the environment they were started with.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::{BaseEnv, Setup};
use crate::environment::{VarName, VarValue};
use crate::readiness::Readiness;

/// An environment given to the setups, and the two processes that dump it.
pub(in super::super) struct Passthrough {
    /// What the setups start with.
    env: BaseEnv,
}

impl Passthrough {
    /// The runtime token, the repository and some more variables, as given.
    pub(in super::super) fn new(
        (token, repository): (&str, &str),
        more: &[(String, String)],
    ) -> Self {
        let clean = |text: &str| text.replace('\0', "");
        let named = more.iter().map(|(k, v)| {
            (format!("T_{}", clean(k).replace('=', "")), clean(v))
        });
        let given = [
            ("ACTIONS_RUNTIME_TOKEN".to_owned(), clean(token)),
            ("GITHUB_REPOSITORY".to_owned(), clean(repository)),
        ];
        let env = named
            .chain(given)
            .map(|(k, v)| (VarName::from(k), VarValue::from(v)))
            .collect();
        Self { env }
    }

    /// The dumps as `NAME=value` entries.
    fn entries(dump: &str) -> BaseEnv {
        dump.split('\0')
            .filter_map(|entry| entry.split_once('='))
            .map(|(k, v)| (VarName::from(k), VarValue::from(v)))
            .collect()
    }

    /// Writes the node action that dumps its environment.
    fn install(repo: &Repo) -> io::Result<()> {
        repo.write(
            ".github/actions/dump/action.yml",
            "name: dump\nruns:\n  using: node24\n  main: main.js\n",
        )?;
        repo.write(
            ".github/actions/dump/main.js",
            concat!(
                "const env = Object.entries(process.env)",
                ".map(([k, v]) => `${k}=${v}`).join('\\0');\n",
                "require('fs').writeFileSync('node.dump', env);\n"
            ),
        )
    }

    /// Runs both and checks each saw every variable unchanged.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        Self::install(&repo)?;
        let run = "- shell: bash\n  run: env -0 > run.dump\n";
        let setups = vec![
            Setup::steps("run", run),
            Setup::action("node", ".github/actions/dump", &[])?,
        ];
        let scene = Scene::of(&repo).with_env(self.env.clone());
        let running =
            repo.start_with(setups, &["run", "node"], scene.contexts()?)?;
        running
            .wait(&Pick::caps(&["run", "node"]))
            .await
            .map_err(io::Error::other)?;
        let seen = ["run.dump", "node.dump"]
            .map(|name| Self::entries(&repo.read(name)));
        assert!(seen.iter().all(|seen| {
            self.env.0.iter().all(|(k, v)| seen.0.get(k) == Some(v))
        }));
        Ok(())
    }
}
