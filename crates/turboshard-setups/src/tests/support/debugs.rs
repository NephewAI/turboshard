//! The shapes Debug prints for the types that hold secrets or machinery.

use std::io;

use super::repo::Repo;
use super::scene::Scene;
use crate::{BaseEnv, LogSink};

/// A base env of generated variables and the run built on it.
pub(in super::super) struct Debugs(Vec<(String, String)>);

impl Debugs {
    /// An env of these variables.
    pub(in super::super) fn new(vars: &[(String, String)]) -> Self {
        Self(vars.to_vec())
    }

    /// Formats the env, the sink, the contexts and the started setups.
    pub(in super::super) fn run(&self) -> io::Result<()> {
        let env: BaseEnv = self
            .0
            .iter()
            .map(|(k, v)| (String::from(k.as_str()), String::from(v.as_str())))
            .collect();
        let shown = format!("{env:?}");
        assert_eq!(shown, format!("BaseEnv({} variables)", env.0.len()));
        assert_eq!(format!("{:?}", LogSink::to_stdout()), "LogSink");
        let repo = Repo::new()?;
        let contexts = Scene::of(&repo).contexts()?;
        assert!(format!("{contexts:?}").contains("SetupContexts"));
        let running = repo.start_with(Vec::new(), &[], contexts)?;
        assert!(format!("{running:?}").contains("order"));
        Ok(())
    }
}
