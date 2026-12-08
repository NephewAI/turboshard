//! Loads a graph of a workspace whose builds are all persistent.

use crate::graph::GraphWalk;
use crate::lib_tests::helpers::FixtureWorkspace;
use crate::lib_tests::helpers::test_failure::TestFailure;

/// A `turbo.json` whose `build` task never ends.
const PERSISTENT_BUILDS: &str = r#"{
  "tasks": {
    "build": { "persistent": true, "cache": false },
    "test": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

impl FixtureWorkspace {
    /// Loads a workspace of `count` persistent builds, which the load does not
    /// run.
    pub(crate) async fn loads_persistent_builds(
        count: usize,
    ) -> Result<(), TestFailure> {
        let fixture = Self::with_package_count(count);
        let written = fixture.write_workspace_with(PERSISTENT_BUILDS)?;
        let root = written.root_dir();
        written.load_graph(&root, GraphWalk::Shared).await?;
        Ok(())
    }
}
