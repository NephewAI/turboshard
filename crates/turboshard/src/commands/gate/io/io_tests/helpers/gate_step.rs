//! A gate step against the mock GitHub and the mock turbo cache.

use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use httpmock::{Method, Mock};
use serde_json::{Value, json};
use tempfile::TempDir;
use turboshard_plan::{
    Label, MatrixEntry, PoolName, Rendered, RenderedRunsOn, RunAttempt, RunId,
    ShardName,
};
use turboshard_turbo::{FailedRecord, RemoteCache, RunKey, TurboSettings};

use crate::commands::StoredPlan;
use crate::commands::commands_tests::helpers::{
    MockCase, build_matrix_entry, run_case_on_runtime,
};
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::hosted_step_variables;

/// The failed list of a shard: `None` when the shard stored none, else the
/// task and first error of each failed task.
pub(crate) type FailedList = Option<&'static [(&'static str, &'static str)]>;

/// The number of runs that this process stored.
static RUNS: AtomicU64 = AtomicU64::new(1);

/// A gate step of a run of its own, in a repository of its own.
pub(crate) struct GateStep {
    /// A directory for the runner's files.
    dir: TempDir,
    /// The run that the step belongs to.
    key: RunKey,
    /// The case that the step belongs to.
    case: MockCase,
}

impl GateStep {
    /// Opens a step of a new run.
    pub(crate) fn open() -> Self {
        let case = MockCase::open_mock_case();
        let key = RunKey {
            repository: case.repository_name().as_str().into(),
            run: RunId(RUNS.fetch_add(1, Ordering::Relaxed)),
            attempt: RunAttempt(1),
        };
        Self {
            dir: tempfile::tempdir().expect("a temporary directory"),
            key,
            case,
        }
    }

    /// Builds the environment of the step, where `more` replaces any variable.
    pub(crate) fn environment(
        &self,
        more: &[(&str, String)],
    ) -> ProcessEnvironment {
        let dir = self.dir.path().display().to_string();
        let path = |name: &str| format!("{dir}/{name}");
        let own = [
            ("GITHUB_REPOSITORY", self.case.repository_name()),
            ("GITHUB_RUN_ID", self.key.run.0.to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            ("GITHUB_WORKSPACE", dir.clone()),
            ("RUNNER_TEMP", dir.clone()),
            ("GITHUB_OUTPUT", path("output")),
            ("GITHUB_STEP_SUMMARY", path("summary")),
            ("GITHUB_PATH", path("path")),
        ];
        let pairs = own.iter().chain(more).map(|(name, value)| {
            (String::from(*name), String::from(value.as_str()))
        });
        let pairs = self.case.turbo_team_values().into_iter().chain(pairs);
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs))
            .expect("the step variables are complete")
    }

    /// Reads what the step wrote to one of the runner's files.
    pub(crate) fn read_file(&self, name: &str) -> String {
        fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }

    /// Stores the run's plan, when `planned`, and the failed list of each
    /// shard, as the plan and run jobs do.
    pub(crate) fn store_run(&self, planned: bool, shards: &[FailedList]) {
        let entries: Vec<MatrixEntry> =
            (0..shards.len()).map(planned_shard).collect();
        let plan = StoredPlan {
            shards: entries.clone(),
            ..StoredPlan::default()
        };
        let settings: TurboSettings =
            self.case.turbo_team_values().into_iter().collect();
        let staging = self.dir.path().to_path_buf();
        let stored = async {
            let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
            if planned {
                cache.put_plan(&self.key, &plan).await?;
            }
            for (entry, list) in entries.iter().zip(shards) {
                let records = list.iter().flat_map(|tasks| tasks.iter());
                let records: Vec<FailedRecord> = records
                    .map(|(task, error)| FailedRecord {
                        task: task.parse().expect("a task id"),
                        error: (*error).to_owned(),
                    })
                    .collect();
                if list.is_some() {
                    cache.put_failed(&self.key, &entry.name, &records).await?;
                }
            }
            Ok::<(), eyre::Report>(cache.finish_uploads().await?)
        };
        run_case_on_runtime(stored).unwrap().unwrap();
    }

    /// Answers the listing of this repository's runs with the given run ids,
    /// for the branch `feat` and the event `pull_request` only.
    pub(crate) fn serve_listing(&self, ids: &[u64]) -> Mock<'static> {
        let repository = self.case.repository_name();
        let path = format!("/repos/{repository}/actions/workflows/ci.yml/runs");
        let run = |id: &u64| {
            json!({
                "id": id,
                "run_attempt": 1,
                "status": "completed",
                "event": "pull_request",
                "head_branch": "feat",
                "head_repository": { "full_name": repository },
                "updated_at": "2024-01-01T00:00:00Z",
            })
        };
        let runs: Vec<Value> = ids.iter().map(run).collect();
        let body = json!({ "total_count": ids.len(), "workflow_runs": runs });
        MockCase::github_mock().mock(|when, then| {
            when.method(Method::GET)
                .path(path)
                .query_param("branch", "feat")
                .query_param("event", "pull_request");
            then.status(200)
                .header("content-type", "application/json")
                .json_body(body);
        })
    }

    /// Gives the variables of a pull request's gate step signed in to the
    /// mock, where this run has the id `this`.
    pub(crate) fn pull_request_variables(
        &self,
        this: u64,
    ) -> Vec<(&'static str, String)> {
        let repository = self.case.repository_name();
        let workflow =
            format!("{repository}/.github/workflows/ci.yml@refs/pull/7/merge");
        vec![
            ("GITHUB_API_URL", MockCase::github_mock().base_url()),
            ("INPUT_GITHUB-TOKEN", "token".to_owned()),
            ("GITHUB_WORKFLOW_REF", workflow),
            ("GITHUB_EVENT_NAME", "pull_request".to_owned()),
            ("GITHUB_HEAD_REF", "feat".to_owned()),
            ("GITHUB_REF_NAME", "7/merge".to_owned()),
            ("GITHUB_RUN_ID", this.to_string()),
        ]
    }
}

/// Builds shard `at` of a stored plan, whose `runs-on` takes each of the three
/// shapes in turn.
fn planned_shard(at: usize) -> MatrixEntry {
    let label = |text: &str| Label::from(text);
    let runs_on = match at % 3 {
        0 => RenderedRunsOn::Label(Rendered::from("ubuntu")),
        1 => RenderedRunsOn::Labels(vec![label("a"), label("b")]),
        _ => RenderedRunsOn::Group {
            group: label("g"),
            labels: vec![label("c")],
        },
    };
    MatrixEntry {
        name: ShardName::from(format!("s{at}")),
        pool: PoolName::from(format!("pool{at}")),
        runs_on,
        ..build_matrix_entry(Vec::new(), BTreeMap::new())
    }
}
