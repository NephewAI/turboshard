//! The environment a case's plans run in.

use super::Failure;
use super::PlanCase;
use super::PlanSetup;
use crate::environment::ProcessEnvironment;
use crate::tests::support::MOCK_SERVER;
use crate::tests::support::hosted_step_variables;
use turboshard_turbo::mock::CacheMock;

impl PlanCase {
    /// The turbo values for this case's team on the shared cache mock.
    pub(super) fn env_settings(&self) -> Vec<(&'static str, String)> {
        vec![
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", format!("team_plan_{}", self.id)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ]
    }

    /// A file the runner would keep for the step, in the case's directory.
    fn runner_file(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    /// The run's identity, the cache and the runner's files.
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
        pairs.extend(
            self.env_settings().into_iter().map(|(n, v)| (n.into(), v)),
        );
        let root = self.checkout_root().display().to_string();
        pairs.push(("GITHUB_WORKSPACE".into(), root));
        pairs
    }

    /// The variables that point at the case's GitHub mock.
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

    /// The environment a plan of `setup` runs in, as a GitHub step.
    pub(super) fn build_environment(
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
