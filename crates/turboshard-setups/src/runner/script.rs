//! This module runs a `run:` step with its script, shell and working directory.

use std::path::PathBuf;

use super::{SetupRun, SetupStep, StepOutputs};
use crate::SetupError;
use crate::runner::files::{ProcessSpec, StepFiles};
use crate::runner::shell::ScriptShell;

/// A `run:` step.
pub(super) struct ScriptStep<'a> {
    /// The step that is being run.
    pub(super) step: &'a SetupStep<'a>,
    /// The script text to run.
    pub(super) source: &'a String,
    /// The shell that the step names, or `None` for the default.
    pub(super) shell: Option<&'a String>,
    /// The `working-directory` of the step, or `None` for the workspace.
    pub(super) directory: Option<&'a String>,
}

impl ScriptStep<'_> {
    /// Resolves the shell that the step names, or the default shell.
    async fn resolve_shell(&self) -> Result<ScriptShell, SetupError> {
        Ok(match self.shell {
            Some(shell) => {
                let text =
                    self.step.cx.interpolate_text(shell.as_ref()).await?;
                let Ok(shell) = text.parse::<ScriptShell>();
                shell
            }
            None => ScriptShell::Default,
        })
    }

    /// Resolves the directory where the step runs, which is its
    /// `working-directory` inside the workspace.
    async fn resolve_directory(
        &self,
        run: &SetupRun,
    ) -> Result<PathBuf, SetupError> {
        let workspace = &run.shared.contexts.run.workspace;
        Ok(match self.directory {
            Some(dir) => workspace
                .join(self.step.cx.interpolate_text(dir.as_ref()).await?),
            None => workspace.clone(),
        })
    }

    /// Runs the script in its shell.
    pub(super) async fn run_script(
        &self,
        run: &mut SetupRun,
    ) -> Result<StepOutputs, SetupError> {
        let text = self.step.cx.interpolate_text(self.source.as_ref()).await?;
        let shell = self.resolve_shell().await?;
        let directory = self.resolve_directory(run).await?;
        let files =
            StepFiles::create_in_temp(run.shared.contexts.runner.temp_dir()?)
                .await?;
        let path = files.script_path(shell.script_extension());
        let context = format!("write {}", path.display());
        tokio::fs::write(&path, &text)
            .await
            .map_err(SetupError::from_io_context(context))?;
        let env =
            run.build_process_env(self.step.frame, &self.step.env, &files);
        let process = ProcessSpec {
            argv: shell.build_argv(&path),
            directory,
            env,
        };
        Ok(run
            .run_process(files, process, self.step.label)
            .await?
            .outputs)
    }
}
