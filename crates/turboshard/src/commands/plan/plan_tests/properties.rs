//! Properties of the affected base, the event, workflow references and recipes.

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use turboshard_config::CapabilityDefinition;
use turboshard_plan::CapName;
use turboshard_setups::{CheckError, InvalidSetupError};

use crate::commands::plan::github::{EventFile, WorkflowHub};
use crate::commands::plan::options::pick_affected_base;
use crate::commands::plan::setups::collect_setup_recipes;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::hosted_step_variables;

/// The places each base may come from; an empty `TURBO_SCM_BASE` counts as
/// unset.
#[derive(Debug, Clone, TypeGenerator)]
struct BaseSources {
    /// The `TURBO_SCM_BASE` value that the step sets.
    env: Option<String>,
    /// The `select.base` value of the config.
    config: Option<String>,
    /// The base commit of the event.
    event: Option<String>,
}

#[test]
fn the_affected_base_is_turbos_then_the_config_then_the_event() {
    check!().with_type::<BaseSources>().for_each(|sources| {
        let extra = sources
            .env
            .iter()
            .map(|value| (String::from("TURBO_SCM_BASE"), value.clone()));
        let pairs = hosted_step_variables(extra);
        let environment = ProcessEnvironment::from_pairs(pairs)?;
        let settings = environment.turbo_settings();
        let base = pick_affected_base(
            &settings,
            sources.config.clone(),
            sources.event.clone(),
        );
        let from_env = sources.env.clone().filter(|value| !value.is_empty());
        let expected = from_env
            .or_else(|| sources.config.clone())
            .or_else(|| sources.event.clone());
        assert_eq!(base, expected);
        Ok::<(), crate::environment::EnvironmentError>(())
    });
}

/// A part that an event payload may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum EventPart {
    /// The repository, with its default branch.
    Repository,
    /// A pull request, with its base commit.
    Pull,
    /// A merge queue entry, with its base commit.
    Queue,
}

/// The parts that make up an event payload.
#[derive(Debug, Clone, TypeGenerator)]
struct EventPayload(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] Vec<EventPart>,
);

impl EventPart {
    /// Renders the part as the event file holds it.
    fn to_json_entry(self) -> (&'static str, Value) {
        match self {
            Self::Repository => {
                ("repository", json!({"default_branch": "trunk"}))
            }
            Self::Pull => ("pull_request", json!({"base": {"sha": "aaa"}})),
            Self::Queue => ("merge_group", json!({"base_sha": "bbb"})),
        }
    }
}

impl EventPayload {
    /// Renders the payload as the event file holds it.
    fn to_json_value(&self) -> Value {
        let parts = self.0.iter().map(|part| part.to_json_entry());
        let named = parts.map(|(name, body)| (name.to_owned(), body));
        Value::Object(named.collect())
    }

    /// Gives the base commit the event should supply: the pull request's, else
    /// the merge queue's.
    fn base_name(&self) -> Option<&'static str> {
        if self.0.contains(&EventPart::Pull) {
            Some("aaa")
        } else {
            self.0.contains(&EventPart::Queue).then_some("bbb")
        }
    }
}

#[test]
fn the_event_gives_the_default_branch_and_the_base() {
    check!().with_type::<EventPayload>().for_each(|payload| {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("event.json");
        std::fs::write(&path, payload.to_json_value().to_string())?;
        let read = EventFile::read_event_file(Some(&path));
        let named = payload.0.contains(&EventPart::Repository);
        let branch = if named { "trunk" } else { "main" };
        assert_eq!(read.default_branch(), branch);
        let base = read.base_commit();
        assert_eq!(base.as_deref(), payload.base_name());
        assert_eq!(EventFile::read_event_file(None).base_commit(), None);
        Ok::<(), std::io::Error>(())
    });
}

/// The pieces of a workflow reference.
#[derive(Debug, Clone, TypeGenerator)]
struct WorkflowRefPieces {
    /// The repository owner.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    owner: String,
    /// The repository name.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    repo: String,
    /// The path of the workflow file.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    file: String,
    /// Whether the reference names another owner first.
    foreign: bool,
}

#[test]
fn a_workflow_ref_is_stripped_to_its_path_in_this_repository() {
    check!()
        .with_type::<WorkflowRefPieces>()
        .for_each(|pieces| {
            let WorkflowRefPieces {
                owner,
                repo,
                file,
                foreign,
            } = pieces;
            let repository = format!("{owner}/{repo}");
            let who = if *foreign { "zzz" } else { owner.as_str() };
            let given = format!(
                "{who}/{repo}/.github/workflows/{file}.yml@refs/heads/main"
            );
            let found = WorkflowHub::workflow_path(&given, &repository);
            let expected = format!(".github/workflows/{file}.yml");
            assert_eq!(found.map(String::from), (!foreign).then_some(expected));
        });
}

#[test]
fn capabilities_become_a_setup_each_unless_they_are_host_traits() {
    let capabilities = produce::<BTreeMap<CapName, CapabilityDefinition>>()
        .with()
        .len(0usize..=3);
    check!()
        .with_generator(capabilities)
        .for_each(|capabilities| match collect_setup_recipes(capabilities) {
            Ok(setups) => {
                let named: BTreeSet<_> =
                    setups.iter().map(|each| &each.capability).collect();
                let wanted: BTreeSet<_> = capabilities
                    .iter()
                    .filter(|(_, each)| {
                        !matches!(each, CapabilityDefinition::Host { .. })
                    })
                    .map(|(name, _)| name)
                    .collect();
                assert_eq!(named, wanted);
            }
            Err(errors) => {
                let unsupported = |each: &CheckError| {
                    matches!(
                        each.problem,
                        InvalidSetupError::Unsupported { .. }
                    )
                };
                assert!(errors.0.iter().all(unsupported));
            }
        });
}
