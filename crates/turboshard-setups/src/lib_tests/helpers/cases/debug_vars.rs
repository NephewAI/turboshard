//! This module holds the debug output of the types that hold secrets or
//! machinery.

use std::io;

use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::{BaseEnv, LogSink};

/// A base env of generated variables and the run built on it.
pub(crate) struct DebugVars(Vec<(String, String)>);

impl DebugVars {
    /// Creates an env of these variables.
    pub(crate) fn new(vars: &[(String, String)]) -> Self {
        Self(vars.to_vec())
    }

    /// Formats the env, the sink, the contexts and the started setups with
    /// `Debug`.
    pub(crate) fn run_case(&self) -> io::Result<()> {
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
