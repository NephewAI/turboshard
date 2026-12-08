//! This module holds the debug output of the types that hold secrets or
//! machinery.

use std::io;

use super::scene_builder::SceneBuilder;
use super::test_repo::TestRepo;
use crate::{BaseEnv, LogSink};

/// A base env of generated variables and the run built on it.
pub(in super::super) struct DebugVars(Vec<(String, String)>);

impl DebugVars {
    /// Creates an env of these variables.
    pub(in super::super) fn new(vars: &[(String, String)]) -> Self {
        Self(vars.to_vec())
    }

    /// Formats the env, the sink, the contexts and the started setups with
    /// `Debug`.
    pub(in super::super) fn run_case(&self) -> io::Result<()> {
        let env: BaseEnv = self
            .0
            .iter()
            .map(|(k, v)| (String::from(k.as_str()), String::from(v.as_str())))
            .collect();
        let shown = format!("{env:?}");
        assert_eq!(shown, format!("BaseEnv({} variables)", env.0.len()));
        assert_eq!(format!("{:?}", LogSink::from(io::stdout())), "LogSink");
        let repo = TestRepo::new()?;
        let contexts = SceneBuilder::from_repo(&repo).build_contexts()?;
        assert!(format!("{contexts:?}").contains("SetupContexts"));
        let running = repo.start_setups_with(Vec::new(), &[], contexts)?;
        assert!(format!("{running:?}").contains("order"));
        Ok(())
    }
}
