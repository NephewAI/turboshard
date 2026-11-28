//! The environment a case's plans run in.

use super::Case;
use super::Failure;
use super::Setup;
use super::mocks::{GITHUB, TURBO_PORT};
use crate::environment::{
    Environment, InputName, InputValue, VarName, VarValue,
};

impl Case {
    /// The turbo values for this case's team on the shared cache mock.
    pub(super) fn settings(&self) -> Vec<(&'static str, String)> {
        vec![
            ("TURBO_API", format!("http://127.0.0.1:{}", *TURBO_PORT)),
            ("TURBO_TEAMID", format!("team_plan_{}", self.id)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ]
    }

    /// A file the runner would keep for the step, in the case's directory.
    fn runner_file(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    /// The run's identity, the cache and the runner's temp.
    fn run_pairs(&self, setup: &Setup) -> Vec<(String, String)> {
        let temp = self.dir.path().join("temp").display().to_string();
        let mut pairs: Vec<(String, String)> = vec![
            ("INPUT_COMMAND".into(), "plan".into()),
            ("GITHUB_RUN_ID".into(), setup.run.to_string()),
            ("GITHUB_RUN_ATTEMPT".into(), "1".into()),
            ("GITHUB_REPOSITORY".into(), format!("{}/repo", self.owner())),
            ("GITHUB_SHA".into(), "d4f8ba57".into()),
            ("GITHUB_EVENT_NAME".into(), "push".into()),
            ("RUNNER_TEMP".into(), temp),
            ("GITHUB_OUTPUT".into(), self.runner_file("output")),
            ("GITHUB_STEP_SUMMARY".into(), self.runner_file("summary")),
            ("GITHUB_PATH".into(), self.runner_file("path")),
        ];
        pairs.extend(self.settings().into_iter().map(|(n, v)| (n.into(), v)));
        let root = self.root().display().to_string();
        pairs.push(("GITHUB_WORKSPACE".into(), root));
        pairs.retain(|(name, _)| !setup.unset.contains(&name.as_str()));
        pairs
    }

    /// The variables that point at the GitHub mock.
    fn github_pairs(&self) -> Vec<(String, String)> {
        let workflow = format!(
            "{}/repo/.github/workflows/ci.yml@refs/heads/main",
            self.owner()
        );
        vec![
            ("GITHUB_API_URL".into(), GITHUB.base_url()),
            ("GITHUB_WORKFLOW_REF".into(), workflow),
            ("INPUT_GITHUB-TOKEN".into(), "run-token".into()),
        ]
    }

    /// The environment a plan of `setup` runs in.
    pub(super) fn environment(
        &self,
        setup: &Setup,
    ) -> Result<Environment, Failure> {
        let mut pairs = self.run_pairs(setup);
        if setup.github {
            pairs.extend(self.github_pairs());
        }
        let input = |(name, value): &(InputName, InputValue)| {
            let upper = name.as_ref().to_uppercase();
            (format!("INPUT_{upper}"), value.to_string())
        };
        pairs.extend(setup.inputs.iter().map(input));
        pairs.extend(setup.vars.iter().cloned());
        let pairs = pairs
            .into_iter()
            .map(|(n, v)| (VarName::from(n), VarValue::from(v)));
        Ok(Environment::from_pairs(pairs)?)
    }
}
