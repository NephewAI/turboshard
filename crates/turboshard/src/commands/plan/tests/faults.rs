//! Properties of every way the plan fails and which failures point at a file.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{
    CONFIG, Failure, PlanCase, PlanFailure, PlanSetup, PlanWorkspace,
};

/// A setup step that reads a secret, which setups cannot see.
const BROKEN_SETUP: &str = concat!(
    "capabilities:\n  s:\n    steps:\n",
    "      - run: echo ${{ secrets.T }}\n"
);

/// A way for the plan to fail.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum PlanFault {
    /// The config file does not exist.
    NoConfig,
    /// The config is not valid YAML.
    BadYaml,
    /// A template reads a variable that `vars` does not set.
    MissingVar,
    /// The profile is not in the config.
    UnknownProfile,
    /// A setup reads `secrets`.
    BrokenSetup,
    /// The repository pins another turbo version.
    OldTurbo,
    /// The `turbo.json` file is not valid JSON.
    BadTurboJson,
    /// A task needs a host capability that no pool has.
    NoEligiblePool,
    /// A task needs a capability that the config lacks.
    UnknownNeeds,
    /// The checkout path is relative instead of absolute.
    RelativeWorkspace,
    /// The running workflow belongs to another repository.
    ForeignWorkflow,
    /// The runner's files refuse every write.
    UnwritableOutputs,
    /// The runner's temp directory holds a `turbo.json` that is not valid JSON;
    /// the plan still succeeds.
    BadTemp,
}

impl PlanFault {
    /// Whether the failure points into a file.
    const fn is_located(self) -> bool {
        matches!(self, Self::BadYaml | Self::BrokenSetup | Self::UnknownNeeds)
    }

    /// Whether the plan still succeeds.
    const fn is_degraded(self) -> bool {
        matches!(self, Self::BadTemp | Self::ForeignWorkflow)
    }

    /// The `turbo.json` content that tags every task.
    fn build_turbo_json_with_tag(tag: &str) -> String {
        let task = format!("{{\"tags\":[\"{tag}\"],\"outputs\":[\"out/**\"]}}");
        format!("{{\"tasks\":{{\"build\":{task},\"test\":{task}}}}}")
    }

    /// Lists the files that the fault replaces.
    fn fault_files(self) -> Vec<(&'static str, String)> {
        let config = ".github/turboshard.yml";
        let more = |extra: &str| (config, format!("{CONFIG}{extra}"));
        match self {
            Self::BadYaml => vec![(config, "tasks: [".to_owned())],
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

    /// Builds the plan to run on the broken case.
    fn fault_setup(self) -> PlanSetup {
        let setup = PlanSetup::for_run(1);
        match self {
            Self::NoConfig => setup.with_input("config", "absent.yml"),
            Self::UnknownProfile => setup.with_input("profile", "ghost"),
            Self::RelativeWorkspace => {
                setup.with_variable("GITHUB_WORKSPACE", "relative/checkout")
            }
            Self::ForeignWorkflow => setup.with_variable(
                "GITHUB_WORKFLOW_REF",
                "other/repo/.github/workflows/ci.yml@refs/heads/main",
            ),
            _ => setup,
        }
    }

    /// Breaks `case` this way and plans, returning the plan's failure when it
    /// fails.
    fn plan_in_case(
        self,
        case: &PlanCase,
    ) -> Result<Option<PlanFailure>, Failure> {
        self.fault_files()
            .into_iter()
            .try_for_each(|(path, text)| case.write(path, &text))?;
        if matches!(self, Self::BadTemp) {
            case.write_temp("turbo.json", "{")?;
        }
        let setup = self.fault_setup();
        Ok(match self {
            Self::UnwritableOutputs => case.plan_unwritable(&setup)?.err(),
            _ => case.attempt_plan(&setup)?.err(),
        })
    }
}

#[test]
fn every_fault_fails_the_plan_and_names_a_file_where_it_has_one() {
    check!()
        .exhaustive()
        .with_type::<PlanFault>()
        .for_each(|fault| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let failure = fault.plan_in_case(&case)?;
            assert_eq!(failure.is_none(), fault.is_degraded());
            let located =
                failure.as_ref().and_then(PlanFailure::find_failure_place);
            assert_eq!(located.is_some(), fault.is_located(), "{failure:?}");
            Ok::<(), Failure>(())
        });
}
