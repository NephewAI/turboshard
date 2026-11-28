//! The shapes Debug prints for the types that hold secrets or machinery.

use std::io;

use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::{BaseEnv, Sink};
use crate::environment::{VarName, VarValue};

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
            .map(|(k, v)| {
                (VarName::from(k.as_str()), VarValue::from(v.as_str()))
            })
            .collect();
        let shown = format!("{env:?}");
        assert_eq!(shown, format!("BaseEnv({} variables)", env.0.len()));
        assert_eq!(format!("{:?}", Sink::stdout()), "Sink");
        let repo = Repo::new()?;
        let contexts = Scene::of(&repo).contexts()?;
        assert!(format!("{contexts:?}").contains("Contexts"));
        let running = repo.start_with(Vec::new(), &[], contexts)?;
        assert!(format!("{running:?}").contains("order"));
        Ok(())
    }
}
