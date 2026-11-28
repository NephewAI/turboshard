//! A `run:` step: its script, shell and working directory.

use std::path::PathBuf;

use super::{Outputs, Run, Step};
use crate::actions::setups::expr::ExprText;
use crate::actions::setups::failure::RunError;
use crate::actions::setups::files::{Process, StepFiles};
use crate::actions::setups::shell::Shell;

/// A `run:` step.
pub(super) struct Script<'a> {
    /// The step being run.
    pub(super) step: &'a Step<'a>,
    /// What to run.
    pub(super) source: &'a ExprText,
    /// The shell it names, if any.
    pub(super) shell: Option<&'a ExprText>,
    /// Its `working-directory`, if any.
    pub(super) directory: Option<&'a ExprText>,
}

impl Script<'_> {
    /// The shell the step names, or the default.
    fn shell(&self) -> Result<Shell, RunError> {
        Ok(match self.shell {
            Some(shell) => {
                let text = self.step.cx.interpolate(shell.as_ref())?;
                let Ok(shell) = text.parse::<Shell>();
                shell
            }
            None => Shell::Default,
        })
    }

    /// Where the step runs: its `working-directory` in the workspace.
    fn directory(&self, run: &Run) -> Result<PathBuf, RunError> {
        let workspace = &run.shared.contexts.workspace;
        Ok(match self.directory {
            Some(dir) => {
                workspace.join(self.step.cx.interpolate(dir.as_ref())?)
            }
            None => workspace.clone(),
        })
    }

    /// Runs the script in its shell.
    pub(super) async fn run(&self, run: &mut Run) -> Result<Outputs, RunError> {
        let text = self.step.cx.interpolate(self.source.as_ref())?;
        let shell = self.shell()?;
        let directory = self.directory(run)?;
        let files =
            StepFiles::create(&run.shared.contexts.temp, run.shared.next())
                .await?;
        let path = files.script(shell.extension());
        tokio::fs::write(&path, shell.wrap(&text))
            .await
            .map_err(RunError::io(format!("write {}", path.display())))?;
        let env = run.process_env(self.step.frame, &self.step.env, &files);
        let process = Process {
            argv: shell.argv(&path),
            directory,
            env,
        };
        Ok(run.exec(files, process, self.step.label).await?.outputs)
    }
}
