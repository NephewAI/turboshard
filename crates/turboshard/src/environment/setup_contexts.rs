//! The builders of the contexts that setups and plan hooks read from the run.

use std::sync::Arc;

use serde_json::Value;
use turboshard_setups::SetupContexts;

use super::ProcessEnvironment;
use crate::github::GitHubClient;

impl ProcessEnvironment {
    /// # Plain Setup Contexts
    ///
    /// Builds what the steps of a setup or a plan hook read from the run: the
    /// run, the runner, the expression helper and the job summary file.
    /// `matrix` is the `matrix` context.
    pub fn build_plain_contexts(
        &self,
        matrix: Value,
    ) -> eyre::Result<SetupContexts> {
        let mut contexts = SetupContexts::new(
            self.run.clone(),
            self.runner.clone(),
            self.base_env(),
            matrix,
        )?;
        if let Some(helper) = self.expressions.clone() {
            contexts = contexts.with_expressions(helper);
        }
        let summary = self.files.summary.iter().cloned();
        Ok(summary.fold(contexts, SetupContexts::with_summary))
    }

    /// # Attach GitHub To Setup Contexts
    ///
    /// Gives the contexts the `github-token`, which `github.token` reads and
    /// with which remote actions download. It fails when GitHub's client cannot
    /// be built.
    pub fn attach_github(
        &self,
        contexts: SetupContexts,
    ) -> eyre::Result<SetupContexts> {
        let github = self
            .github_token()
            .map(|token| GitHubClient::try_from(self).map(|api| (token, api)));
        Ok(match github.transpose()? {
            Some((token, api)) => {
                contexts.with_token(token).with_zipballs(Arc::new(api))
            }
            None => contexts,
        })
    }

    /// # Setup Contexts
    ///
    /// Builds the plain contexts with GitHub attached.
    pub fn build_setup_contexts(
        &self,
        matrix: Value,
    ) -> eyre::Result<SetupContexts> {
        self.attach_github(self.build_plain_contexts(matrix)?)
    }
}

#[cfg(test)]
mod setup_contexts_tests;
