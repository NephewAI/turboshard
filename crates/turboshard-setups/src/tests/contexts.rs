//! The contexts setups read: the runner, the matrix and the event.

use crate::tests::support::{CaseBudget, CaseCount};
use std::collections::BTreeMap;

use bolero::check;

use super::support::{
    IdentityCase, RunnerMatrix, SceneBuilder, TestRepo, block_on_future,
};
use crate::{MatrixContext, RunnerArch, RunnerOs, SecretValue};

#[tokio::test(flavor = "multi_thread")]
async fn the_runner_context_spells_the_system_and_the_architecture() {
    check!()
        .with_generator((0_usize..3, 0_usize..4))
        .exhaustive()
        .for_each(|(os, arch)| {
            block_on_future(RunnerMatrix::new(*os, *arch).run_case())
        });
}

#[test]
fn a_runner_value_parses_back_from_how_it_prints() {
    check!()
        .with_type::<(RunnerOs, RunnerArch)>()
        .for_each(|(os, arch)| {
            assert_eq!(os.to_string().parse::<RunnerOs>().ok(), Some(*os));
            assert_eq!(
                arch.to_string().parse::<RunnerArch>().ok(),
                Some(*arch)
            );
        });
}

#[test]
fn text_is_a_runner_value_only_when_it_prints_back_as_itself() {
    check!().with_type::<String>().for_each(|text| {
        let os = text.parse::<RunnerOs>().ok().map(|os| os.to_string());
        let arch = text.parse::<RunnerArch>().ok().map(|arch| arch.to_string());
        assert!(os.is_none_or(|spelled| spelled == *text));
        assert!(arch.is_none_or(|spelled| spelled == *text));
    });
}

#[test]
fn a_secret_prints_without_its_value() {
    check!().with_type::<String>().for_each(|text| {
        let secret = SecretValue::from(text.clone());
        assert_eq!(format!("{secret:?}"), "SecretValue(..)");
    });
}

#[test]
fn a_matrix_entry_is_json_exactly_when_it_has_no_keys_of_bytes() {
    check!()
        .with_type::<BTreeMap<Vec<u8>, u8>>()
        .for_each(|entry| {
            let made = MatrixContext::from_entry(entry);
            assert_eq!(made.is_ok(), entry.is_empty());
            if let Err(error) = made {
                assert!(error.to_string().contains("isn't JSON"));
            }
        });
}

#[test]
fn an_event_file_is_read_exactly_when_it_holds_json() {
    check!().with_type::<(String, Vec<u8>, bool)>().for_each(
        |(text, bytes, json)| {
            let repo = TestRepo::new()?;
            let path = repo.work_dir().join("event.json");
            let body = if *json {
                serde_json::json!({ "text": text }).to_string().into_bytes()
            } else {
                bytes.clone()
            };
            std::fs::write(&path, &body)?;
            let made = SceneBuilder::from_repo(&repo)
                .with_event(path)
                .build_contexts();
            let parsed = std::str::from_utf8(&body).is_ok_and(|t| {
                serde_json::from_str::<serde_json::Value>(t).is_ok()
            });
            assert_eq!(made.is_ok(), parsed);
            if let Err(error) = made {
                assert!(error.to_string().contains("the event file"));
            }
            Ok::<_, std::io::Error>(())
        },
    );
}

/// How many cases the property below runs.
static CONTEXTS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn the_github_context_carries_the_runs_identity_and_a_masked_token() {
    check!().with_type::<([String; 7], u64, bool)>().for_each(
        |(words, number, token)| {
            if !CONTEXTS.try_spend_case() {
                return Ok(());
            }
            block_on_future(
                IdentityCase::new(words, *number, *token).run_case(),
            )
        },
    );
}

#[test]
fn the_planners_run_takes_what_the_workflow_run_sets_and_defaults_the_rest() {
    check!()
        .with_type::<(Option<u64>, Option<u32>, Option<String>, Option<String>)>()
        .for_each(|(id, attempt, sha, event)| {
            let run = crate::RunContext {
                run_id: id.map(turboshard_plan::RunId),
                run_attempt: attempt.map(turboshard_plan::RunAttempt),
                sha: sha.clone(),
                event_name: event.clone(),
                ..crate::RunContext::default()
            };
            let planned = turboshard_plan::RunContext::from(&run);
            let default = turboshard_plan::RunContext::default();
            let wanted = turboshard_plan::RunContext {
                run_id: id.map_or(default.run_id, turboshard_plan::RunId),
                run_attempt: attempt
                    .map_or(default.run_attempt, turboshard_plan::RunAttempt),
                sha: sha
                    .clone()
                    .map_or(default.sha, turboshard_plan::Sha::from),
                event: event
                    .clone()
                    .map_or(default.event, turboshard_plan::Event::from),
            };
            assert_eq!(planned, wanted);
        });
}
