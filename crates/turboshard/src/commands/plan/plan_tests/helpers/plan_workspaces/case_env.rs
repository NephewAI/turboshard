//! Test code that builds the environment a case's plans run in.

use super::Failure;
use super::PlanCase;
use super::PlanSetup;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::shared_mocks::MOCK_SERVER;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;

impl PlanCase {
    /// Gives a file that the runner would keep for the step, placed in the
    /// case's directory.
    fn runner_file(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    /// Builds the run's identity, the cache variables and the runner's files.
    fn run_pairs(&self, setup: &PlanSetup) -> Vec<(String, String)> {
        let temp = self.dir.path().join("temp").display().to_string();
        let mut pairs: Vec<(String, String)> = vec![
            ("INPUT_COMMAND".into(), "plan".into()),
            ("GITHUB_RUN_ID".into(), setup.run.to_string()),
            ("GITHUB_RUN_ATTEMPT".into(), "1".into()),
            (
                "GITHUB_REPOSITORY".into(),
                format!("{}/repo", self.owner_name()),
            ),
            ("GITHUB_SHA".into(), "d4f8ba57".into()),
            ("GITHUB_EVENT_NAME".into(), "push".into()),
            ("RUNNER_TEMP".into(), temp),
            ("GITHUB_OUTPUT".into(), self.runner_file("output")),
            ("GITHUB_STEP_SUMMARY".into(), self.runner_file("summary")),
            ("GITHUB_PATH".into(), self.runner_file("path")),
        ];
        pairs.extend(self.mock_case().turbo_team_values());
        let root = self.checkout_root().display().to_string();
        pairs.push(("GITHUB_WORKSPACE".into(), root));
        pairs
    }

    /// Builds the variables that point at the case's GitHub mock.
    fn github_pairs(&self) -> Vec<(String, String)> {
        let workflow = format!(
            "{}/repo/.github/workflows/ci.yml@refs/heads/main",
            self.owner_name()
        );
        vec![
            ("GITHUB_API_URL".into(), MOCK_SERVER.base_url()),
            ("GITHUB_WORKFLOW_REF".into(), workflow),
            ("INPUT_GITHUB-TOKEN".into(), "run-token".into()),
        ]
    }

    /// Builds the environment in which a plan of `setup` runs, as a GitHub
    /// step.
    pub(crate) fn build_environment(
        &self,
        setup: &PlanSetup,
    ) -> Result<ProcessEnvironment, Failure> {
        let mut pairs = self.run_pairs(setup);
        pairs.extend(self.github_pairs());
        let input = |(name, value): &(String, String)| {
            let upper = name.as_str().to_uppercase();
            (format!("INPUT_{upper}"), value.clone())
        };
        pairs.extend(setup.inputs.iter().map(input));
        pairs.extend(setup.vars.iter().cloned());
        Ok(ProcessEnvironment::from_pairs(hosted_step_variables(
            pairs,
        ))?)
    }
}
