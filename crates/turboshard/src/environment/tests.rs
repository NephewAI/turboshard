//! Properties of the environment and the inputs read from it.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use super::*;

/// A command's inputs, as a command would declare them.
#[derive(Debug, Clone, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
struct Sample {
    /// A plain string, kept as it is.
    name: String,
    /// A number that may be empty.
    defer_to: Option<u32>,
    /// A number with a longer name.
    max_runners: u16,
    /// A flag.
    force: bool,
    /// A signed number.
    offset: i32,
}

/// Whether a variable's parser accepts some text.
type Accepts = fn(&str) -> bool;

/// An input holding a JSON list.
#[derive(Deserialize)]
struct Holder {
    /// The list.
    list: JsonInput<Vec<u8>>,
}

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// The environment didn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// The inputs didn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// JSON failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// What a GitHub step sets, all parseable.
const GITHUB: [(&str, &str); 22] = [
    ("GITHUB_ACTIONS", "true"),
    ("GITHUB_REPOSITORY", "nephewai/turboshard"),
    ("GITHUB_API_URL", "https://api.github.com"),
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_RUN_ID", "45812345678"),
    ("GITHUB_RUN_ATTEMPT", "2"),
    (
        "GITHUB_WORKFLOW_REF",
        "o/r/.github/workflows/ci.yml@refs/heads/main",
    ),
    ("GITHUB_EVENT_NAME", "pull_request"),
    ("GITHUB_EVENT_PATH", "/runner/event.json"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/pull/7/merge"),
    ("GITHUB_REF_NAME", "7/merge"),
    ("GITHUB_WORKSPACE", "/work"),
    ("GITHUB_OUTPUT", "/runner/output"),
    ("GITHUB_STEP_SUMMARY", "/runner/summary"),
    ("GITHUB_ENV", "/runner/env"),
    ("GITHUB_PATH", "/runner/path"),
    ("GITHUB_STATE", "/runner/state"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
    ("RUNNER_TEMP", "/runner/temp"),
    ("RUNNER_TOOL_CACHE", "/runner/tools"),
];

#[test]
fn inputs_parse_back_from_their_variables_hyphens_and_all() {
    check!().with_type::<Sample>().for_each(|sample| {
        let defer = sample
            .defer_to
            .map(|n| format!(" {n} "))
            .unwrap_or_default();
        let pairs = [
            ("INPUT_NAME", sample.name.clone()),
            ("INPUT_DEFER-TO", defer),
            ("INPUT_MAX-RUNNERS", sample.max_runners.to_string()),
            ("INPUT_FORCE", sample.force.to_string().to_uppercase()),
            ("INPUT_OFFSET", sample.offset.to_string()),
        ];
        let pairs = pairs
            .into_iter()
            .map(|(n, v)| (VarName::from(n), VarValue::from(v)));
        let environment = Environment::from_pairs(pairs)?;
        assert_eq!(&environment.inputs.parse::<Sample>()?, sample);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_input_that_does_not_parse_names_itself() {
    check!().with_type::<(String, bool)>().for_each(|(text, in_range)| {
        let value = if *in_range { "70000".to_owned() } else { text.clone() };
        let pairs = [("INPUT_MAX-RUNNERS", value), ("INPUT_NAME", String::new())];
        let set = |(n, v): (&str, String)| (n.into(), v.into());
        let pairs = pairs.into_iter().map(set);
        let inputs = Environment::from_pairs(pairs)?.inputs;
        let parsed = inputs.parse::<Sample>();
        let Err(InputError::Invalid(error)) = parsed else {
            return Err(CaseError::Input(InputError::NoCommand));
        };
        let named = matches!(&error, FieldError::At { input, .. } if input.as_ref() == "max-runners");
        let missing = error.to_string().starts_with("missing field");
        assert!(named || missing, "{error}");
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_github_step_missing_variables_fails_naming_exactly_those() {
    check!().with_type::<[bool; 21]>().for_each(|removed| {
        let required: Vec<&str> =
            Var::REQUIRED_ON_GITHUB.iter().map(|var| var.0).collect();
        let gone: Vec<&str> = required
            .iter()
            .zip(removed)
            .filter(|(_, r)| **r)
            .map(|(n, _)| *n)
            .collect();
        let kept = GITHUB.iter().filter(|(name, _)| !gone.contains(name));
        let pairs = kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        match Environment::from_pairs(pairs) {
            Err(EnvironmentError::Missing { names }) => {
                let named: Vec<&str> =
                    names.0.iter().map(AsRef::as_ref).collect();
                assert_eq!(named, gone);
            }
            other => assert!(gone.is_empty() && other.is_ok(), "{other:?}"),
        }
    });
}

#[test]
fn off_github_nothing_is_required() {
    check!().with_type::<[bool; 21]>().for_each(|removed| {
        let required: Vec<&str> =
            Var::REQUIRED_ON_GITHUB.iter().map(|var| var.0).collect();
        let gone: Vec<&str> = required
            .iter()
            .zip(removed)
            .filter(|(_, r)| **r)
            .map(|(n, _)| *n)
            .collect();
        let kept = GITHUB.iter().filter(|(name, _)| {
            !gone.contains(name) && *name != "GITHUB_ACTIONS"
        });
        let pairs = kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        let environment = Environment::from_pairs(pairs)?;
        assert!(!environment.run.on_github());
        assert_eq!(environment.run.host, Host::Local);
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn a_complete_github_step_reads_its_run_and_runner_values() {
    check!().with_type::<(u64, u32, String, String)>().for_each(
        |(run_id, attempt, head, runner)| {
            let kept = GITHUB.iter().filter(|(name, _)| !name.contains("RUN_"));
            let pairs =
                kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
            let set =
                |n: &str, v: String| (VarName::from(n), VarValue::from(v));
            let environment = Environment::from_pairs(pairs.chain([
                set("GITHUB_RUN_ID", run_id.to_string()),
                set("GITHUB_RUN_ATTEMPT", attempt.to_string()),
                set("GITHUB_HEAD_REF", head.clone()),
                set("RUNNER_NAME", runner.clone()),
            ]))?;
            assert_eq!(environment.run.run_id, Some(RunId(*run_id)));
            assert_eq!(environment.run.run_attempt, Some(RunAttempt(*attempt)));
            let head_ref = environment.run.head_ref.map(|r| r.to_string());
            assert_eq!(head_ref.as_ref(), Some(head));
            let name = environment.runner.name.map(|n| n.to_string());
            assert_eq!(name.as_ref(), Some(runner));
            Ok::<(), EnvironmentError>(())
        },
    );
}

#[test]
fn a_complete_github_step_reads_its_files_paths_and_names() {
    check!().with_type::<String>().for_each(|build| {
        let pairs = GITHUB
            .iter()
            .map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        let build_var = (
            VarName::from("TURBOSHARD_NO_MATCHING_BUILD"),
            VarValue::from(build.as_str()),
        );
        let environment = Environment::from_pairs(pairs.chain([build_var]))?;
        assert_eq!(environment.runner.os, Some(RunnerOs::Linux));
        assert_eq!(environment.runner.arch, Some(RunnerArch::X64));
        assert_eq!(
            environment.files.output,
            Some(PathBuf::from("/runner/output"))
        );
        assert_eq!(
            environment.files.state,
            Some(PathBuf::from("/runner/state"))
        );
        assert_eq!(environment.run.workspace, Some(PathBuf::from("/work")));
        let seen = environment.no_matching_build.map(|b| b.to_string());
        assert_eq!(seen.as_ref(), Some(build));
        let repository = environment.run.repository.map(|r| r.to_string());
        assert_eq!(repository.as_deref(), Some("nephewai/turboshard"));
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn() {
    check!()
        .with_type::<(Option<LogLevel>, bool, bool)>()
        .for_each(|(level, debug, shout)| {
            let text = level.map(|l| format!("{l:?}").to_lowercase());
            let text = text.map(|t| if *shout { t.to_uppercase() } else { t });
            let debug = debug
                .then(|| (VarName::from("RUNNER_DEBUG"), VarValue::from("1")));
            let log = text
                .map(|t| (VarName::from("TURBOSHARD_LOG"), VarValue::from(t)));
            let environment =
                Environment::from_pairs(debug.iter().cloned().chain(log))?;
            let fallback = if debug.is_some() {
                LogLevel::Debug
            } else {
                LogLevel::Warn
            };
            assert_eq!(environment.log, level.unwrap_or(fallback));
            Ok::<(), EnvironmentError>(())
        });
}

#[test]
fn a_value_that_does_not_parse_names_its_variable() {
    check!().with_type::<String>().for_each(|text| {
        let accepts: [(&str, Accepts); 5] = [
            ("GITHUB_RUN_ID", |t| t.parse::<u64>().is_ok()),
            ("GITHUB_RUN_ATTEMPT", |t| t.parse::<u32>().is_ok()),
            ("RUNNER_OS", |t| ["Linux", "Windows", "macOS"].contains(&t)),
            ("RUNNER_ARCH", |t| {
                ["X86", "X64", "ARM", "ARM64"].contains(&t)
            }),
            ("TURBOSHARD_LOG", |t| {
                ["error", "warn", "info", "debug", "trace"]
                    .contains(&t.to_lowercase().as_str())
            }),
        ];
        for (name, valid) in accepts {
            let pairs = [(VarName::from(name), VarValue::from(text.as_str()))];
            match Environment::from_pairs(pairs) {
                Err(EnvironmentError::Invalid {
                    name: found, value, ..
                }) => {
                    assert!(!valid(text));
                    assert_eq!(
                        (found.as_ref(), value.as_ref()),
                        (name, text.as_str())
                    );
                }
                other => assert!(valid(text) && other.is_ok(), "{other:?}"),
            }
        }
    });
}

#[test]
fn a_named_secret_reads_back_and_the_environment_never_prints_it() {
    check!()
        .with_type::<(Vec<(VarName, u32)>, VarName)>()
        .for_each(|(pairs, other)| {
            let value = |n: &u32| VarValue::from(format!("s3cret-{n}-value"));
            let pairs: Vec<(VarName, VarValue)> = pairs
                .iter()
                .map(|(name, n)| (name.clone(), value(n)))
                .collect();
            let environment = Environment::from_pairs(pairs.clone())?;
            let printed = format!("{environment:?}");
            for (name, secret) in &pairs {
                assert!(!printed.contains(secret.as_ref()));
                let last =
                    pairs.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v);
                let read = environment.secret(name);
                assert_eq!(
                    read.as_ref().map(AsRef::as_ref),
                    last.map(AsRef::as_ref)
                );
                assert_eq!(format!("{read:?}"), "Some(Secret(..))");
            }
            assert_eq!(
                environment.secret(other).is_some(),
                pairs.iter().any(|(n, _)| n == other)
            );
            Ok::<(), EnvironmentError>(())
        });
}

#[test]
fn the_github_token_is_the_input_of_that_name() {
    check!().with_type::<Option<String>>().for_each(|token| {
        let pairs = token.iter().map(|t| {
            (
                VarName::from("INPUT_GITHUB-TOKEN"),
                VarValue::from(t.as_str()),
            )
        });
        let environment = Environment::from_pairs(pairs)?;
        let read = environment.github_token();
        assert_eq!(read.as_ref().map(AsRef::as_ref), token.as_deref());
        Ok::<(), EnvironmentError>(())
    });
}

#[test]
fn json_inputs_parse_whole_documents_and_refuse_others() {
    check!()
        .with_type::<(Vec<u8>, bool)>()
        .for_each(|(numbers, break_it)| {
            let json = serde_json::to_string(numbers)?;
            let text = if *break_it { format!("{json}]") } else { json };
            let pairs = [(InputName::from("list"), InputValue::from(text))];
            let inputs: Inputs = pairs.into_iter().collect();
            match inputs.parse::<Holder>() {
                Ok(holder) => assert!(
                    !break_it && holder.list == JsonInput(numbers.clone())
                ),
                Err(error) => {
                    assert!(*break_it && error.to_string().contains("parse"));
                }
            }
            Ok::<(), serde_json::Error>(())
        });
}

#[test]
fn no_color_asks_for_plain_text_only_when_it_is_set_and_not_empty() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value
            .iter()
            .map(|v| (VarName::from("NO_COLOR"), VarValue::from(v.as_str())));
        let environment = Environment::from_pairs(pairs)?;
        let asked = value.as_ref().is_some_and(|v| !v.is_empty());
        let expected = if asked {
            NoColor::Requested
        } else {
            NoColor::Unset
        };
        assert_eq!(environment.no_color, expected);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_test_fault_is_read_from_its_variable_and_nothing_else_names_one() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value.iter().map(|v| {
            (
                VarName::from("TURBOSHARD_TEST_FAULT"),
                VarValue::from(v.as_str()),
            )
        });
        let built = Environment::from_pairs(pairs);
        let panics = value.as_deref() == Some("panic");
        let expected = match (value.is_some(), panics) {
            (false, _) => Some(Fault::None),
            (true, true) => Some(Fault::Panic),
            (true, false) => None,
        };
        assert_eq!(built.ok().map(|environment| environment.fault), expected);
    });
}

#[test]
fn the_executable_is_unknown_until_given_and_is_never_a_variable() {
    check!().with_type::<String>().for_each(|path| {
        let environment = Environment::from_pairs([])?;
        assert_eq!(environment.executable, None);
        let given = environment.with_executable(PathBuf::from(path));
        assert_eq!(given.executable, Some(PathBuf::from(path)));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn only_the_text_true_names_github_as_the_host() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let expected = if value.as_deref() == Some("true") {
            Host::Github
        } else {
            Host::Local
        };
        assert_eq!(Host::of(value.as_deref()), expected);
    });
}
