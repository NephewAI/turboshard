//! Every way the plan fails, and which of them name a file.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{
    CONFIG, Failure, PlanCase, PlanSetup, PlanWorkspace, find_failure_place,
};

/// A setup step that reads a secret, which setups cannot see.
const BROKEN_SETUP: &str = concat!(
    "capabilities:\n  s:\n    steps:\n",
    "      - run: echo ${{ secrets.T }}\n"
);

/// A way for the plan to fail.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum PlanFault {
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

impl PlanFault {
    /// Whether the failure points into a file.
    const fn is_located(self) -> bool {
        matches!(self, Self::BadYaml | Self::BrokenSetup | Self::UnknownNeeds)
    }

    /// The turbo.json that tags every task.
    fn build_turbo_json_with_tag(tag: &str) -> String {
        let task = format!("{{\"tags\":[\"{tag}\"],\"outputs\":[\"out/**\"]}}");
        format!("{{\"tasks\":{{\"build\":{task},\"test\":{task}}}}}")
    }

    /// The files the fault replaces.
    fn fault_files(self) -> Vec<(&'static str, String)> {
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
                ("turbo.json", Self::build_turbo_json_with_tag("needs:kvm")),
            ],
            Self::UnknownNeeds => {
                vec![(
                    "turbo.json",
                    Self::build_turbo_json_with_tag("needs:ghost"),
                )]
            }
            _ => Vec::new(),
        }
    }

    /// The plan to run on the broken case.
    fn fault_setup(self) -> PlanSetup {
        let setup = PlanSetup::for_run(1);
        match self {
            Self::NoConfig => setup.with_input("config", "absent.yml"),
            Self::UnknownProfile => setup.with_input("profile", "ghost"),
            _ => setup,
        }
    }
}

#[test]
fn every_fault_fails_the_plan_and_names_a_file_where_it_has_one() {
    check!()
        .exhaustive()
        .with_type::<PlanFault>()
        .for_each(|fault| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            fault
                .fault_files()
                .into_iter()
                .try_for_each(|(path, text)| case.write(path, &text))?;
            let failure = case.attempt_plan(&fault.fault_setup())?.err();
            assert!(failure.is_some());
            let located = failure.as_ref().and_then(find_failure_place);
            assert_eq!(located.is_some(), fault.is_located(), "{failure:?}");
            Ok::<(), Failure>(())
        });
}
