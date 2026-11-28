//! Every way the plan fails, and the exit code each takes.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CONFIG, Case, Failure, Setup, Workspace};
use crate::commands::PlanFailure;
use crate::exit::{Classified, Exit};

/// A setup step that reads a secret, which setups cannot see.
const BROKEN_SETUP: &str = concat!(
    "capabilities:\n  s:\n    steps:\n",
    "      - run: echo ${{ secrets.T }}\n"
);

/// Comment lines above the broken setup, which move it down the file.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Padding(#[generator(0..4u8)] u8);

/// A way for the plan to fail, and the exit code it is documented to take.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Fault {
    /// `GITHUB_WORKSPACE` is unset.
    NoWorkspace,
    /// The config file isn't there.
    NoConfig,
    /// The config isn't YAML.
    BadYaml,
    /// A template reads a variable `vars` doesn't set.
    MissingVar,
    /// The profile isn't in the config.
    UnknownProfile,
    /// A setup reads `secrets`.
    BrokenSetup,
    /// The repository pins another turbo.
    OldTurbo,
    /// turbo.json isn't JSON.
    BadTurboJson,
    /// A task needs a host capability no pool has.
    NoEligiblePool,
    /// A task needs a capability the config lacks.
    UnknownNeeds,
}

impl Fault {
    /// The exit code the fault is documented to take.
    const fn exit(self) -> Exit {
        match self {
            Self::OldTurbo | Self::BadTurboJson => Exit::Turbo,
            Self::NoEligiblePool => Exit::NoPool,
            _ => Exit::Config,
        }
    }

    /// Whether the failure points into a file.
    const fn located(self) -> bool {
        matches!(self, Self::BadYaml | Self::BrokenSetup | Self::UnknownNeeds)
    }

    /// The turbo.json that tags every task.
    fn tagged(tag: &str) -> String {
        let task = format!("{{\"tags\":[\"{tag}\"],\"outputs\":[\"out/**\"]}}");
        format!("{{\"tasks\":{{\"build\":{task},\"test\":{task}}}}}")
    }

    /// The files the fault replaces.
    fn files(self) -> Vec<(&'static str, String)> {
        let config = ".github/turboshard.yml";
        let more = |extra: &str| (config, format!("{CONFIG}{extra}"));
        match self {
            Self::BadYaml => vec![(config, "version: 1\nturbo: [".to_owned())],
            Self::MissingVar => vec![more("env: { X: '{spot}' }\n")],
            Self::BrokenSetup => vec![more(BROKEN_SETUP)],
            Self::OldTurbo => vec![(
                "package.json",
                concat!(
                    r#"{"name":"root","private":true,"#,
                    r#""devDependencies":{"turbo":"2.0.0"}}"#
                )
                .to_owned(),
            )],
            Self::BadTurboJson => vec![("turbo.json", "{".to_owned())],
            Self::NoEligiblePool => vec![
                more("capabilities:\n  kvm: { host: true }\n"),
                ("turbo.json", Self::tagged("needs:kvm")),
            ],
            Self::UnknownNeeds => {
                vec![("turbo.json", Self::tagged("needs:ghost"))]
            }
            _ => Vec::new(),
        }
    }

    /// The plan to run on the broken case.
    fn setup(self) -> Setup {
        let setup = Setup::run(1);
        match self {
            Self::NoWorkspace => setup.without_workspace(),
            Self::NoConfig => setup.input("config", "absent.yml"),
            Self::UnknownProfile => setup.input("profile", "ghost"),
            _ => setup,
        }
    }
}

#[test]
fn every_error_exits_with_its_documented_code() {
    check!()
        .exhaustive()
        .with_type::<Fault>()
        .for_each(|fault| {
            let case = Case::open(&Workspace::single())?;
            for (path, text) in fault.files() {
                case.write(path, &text)?;
            }
            let failure = case.attempt(&fault.setup()).err();
            let exit = failure.as_ref().map(Classified::exit);
            assert_eq!(exit, Some(fault.exit()), "{failure:?}");
            let located = failure.as_ref().and_then(Classified::location);
            assert_eq!(located.is_some(), fault.located(), "{failure:?}");
            Ok::<(), Failure>(())
        });
}

#[test]
fn a_broken_setup_is_reported_at_its_place_in_the_config() {
    check!()
        .with_type::<Padding>()
        .exhaustive()
        .for_each(|Padding(pad)| {
            let case = Case::open(&Workspace::single())?;
            let pad = "#\n".repeat(usize::from(*pad));
            let text = format!("{CONFIG}{pad}{BROKEN_SETUP}");
            case.write(".github/turboshard.yml", &text)?;
            let failure = case.attempt(&Setup::run(1)).err();
            let Some(PlanFailure::Setups(problems)) = &failure else {
                return Err(Failure::Missing("setup problems"));
            };
            assert!(problems.to_string().contains("turboshard.yml:"));
            let at = failure.as_ref().and_then(Classified::location);
            let mut lines = text.lines().zip(1..);
            let line = at
                .as_ref()
                .and_then(|at| lines.find(|(_, n)| *n == at.line.0));
            let broken = line.is_some_and(|(line, _)| line.trim() == "steps:");
            assert!(broken, "{at:?}");
            Ok(())
        });
}
