//! Properties of a prepared shard.

use std::collections::BTreeMap;
use std::fs;

use bolero::check;
use indexmap::IndexMap;
use turboshard_plan::ShardName;

use super::*;
use crate::commands::run::tests::support::CaseError;
use crate::commands::run::tests::support::shard::OneShard;
use crate::environment::JsonInput;

/// A config with one pool and no setups.
const CONFIG: &str = concat!(
    "version: 1\n",
    "turbo: { tasks: [build] }\n",
    "pools: { box: { runs-on: ubuntu-latest } }\n",
);

#[test]
fn the_setups_see_the_directory_the_process_started_in_as_the_workspace() {
    check!().with_type::<ShardName>().for_each(|name| {
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(dir.path().join(".github"))?;
        fs::write(dir.path().join(".github/turboshard.yml"), CONFIG)?;
        let mut environment = Environment::from_pairs([])?;
        environment.working_directory = Some(dir.path().to_path_buf());
        let mut entry = OneShard::entry(IndexMap::new(), BTreeMap::new());
        entry.name = name.clone();
        let inputs = RunInputs {
            config: None,
            force: None,
            shard: JsonInput(entry),
        };
        let seen = |error: RunError| CaseError::Run(error.to_string());
        let prepared = Prepared::new(&inputs, &environment).map_err(seen)?;
        let contexts = prepared.contexts().map_err(seen)?;
        let shown = format!("{contexts:?}");
        assert!(shown.contains(&dir.path().display().to_string()), "{shown}");
        Ok::<(), CaseError>(())
    });
}
