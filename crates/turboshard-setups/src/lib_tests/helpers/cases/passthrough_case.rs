//! This module holds a run step and a node action that see the environment they
//! were started with.

use std::io;

use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{BaseEnv, SetupRecipe};

/// An environment given to the setups and the two processes that dump it.
pub(crate) struct PassthroughCase {
    /// The environment that the setups start with.
    env: BaseEnv,
}

impl PassthroughCase {
    /// Creates the case from the runtime token, the repository and some more
    /// variables, as given.
    pub(crate) fn new(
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
        let env = named.chain(given).collect();
        Self { env }
    }

    /// Parses the dumps into `NAME=value` entries.
    fn parse_dump_entries(dump: &str) -> BaseEnv {
        dump.split('\0')
            .filter_map(|entry| entry.split_once('='))
            .map(|(k, v)| (String::from(k), String::from(v)))
            .collect()
    }

    /// Writes the node action that dumps its environment.
    fn write_env_dump_action(repo: &TestRepo) -> io::Result<()> {
        repo.write_file(
            ".github/actions/dump/action.yml",
            "name: dump\nruns:\n  using: node24\n  main: main.js\n",
        )?;
        repo.write_file(
            ".github/actions/dump/main.js",
            concat!(
                "const env = Object.entries(process.env)",
                ".map(([k, v]) => `${k}=${v}`).join('\\0');\n",
                "require('fs').writeFileSync('node.dump', env);\n"
            ),
        )
    }

    /// Runs both processes and checks that each saw every variable unchanged.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        Self::write_env_dump_action(&repo)?;
        let run = "- shell: bash\n  run: env -0 > run.dump\n";
        let setups = vec![
            SetupRecipe::from_steps_yaml("run", run),
            SetupRecipe::from_local_action(
                "node",
                ".github/actions/dump",
                &[],
            )?,
        ];
        let scene = SceneBuilder::from_repo(&repo).with_env(self.env.clone());
        let running = repo.start_setups_with(
            setups,
            &["run", "node"],
            scene.build_contexts()?,
        )?;
        running
            .wait_for(&pick_caps(&["run", "node"]))
            .await
            .map_err(io::Error::other)?;
        let seen = ["run.dump", "node.dump"]
            .map(|name| Self::parse_dump_entries(&repo.read_file(name)));
        assert!(seen.iter().all(|seen| {
            self.env.0.iter().all(|(k, v)| seen.0.get(k) == Some(v))
        }));
        Ok(())
    }
}
