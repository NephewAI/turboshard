//! A misspelt tag is annotated in the turbo.json that writes it.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CONFIG, Failure, PlanCase, PlanSetup, PlanWorkspace};
use crate::commands::PlanCommandError;
use crate::diagnostic_report::DiagnosticReport;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

/// Which turbo.json writes the misspelt tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum PlaceHome {
    /// The package's, which extends the root's.
    WorkspacePackage,
    /// The root's.
    Root,
}

impl PlaceHome {
    /// The file, its text, and the line its tag is on, at column 16.
    const fn to_file_place(self) -> (&'static str, &'static str, u32) {
        match self {
            Self::WorkspacePackage => (
                "packages/p0/turbo.json",
                concat!(
                    "{\n  \"extends\": [\"//\"],\n  \"tasks\": {\n",
                    "    \"build\": {\n      \"tags\": [\"needs:macoss\"]\n",
                    "    }\n  }\n}\n"
                ),
                5,
            ),
            Self::Root => (
                "turbo.json",
                concat!(
                    "{\n  \"ui\": \"stream\",\n  \"tasks\": {\n",
                    "    \"test\": {},\n    \"build\": {\n",
                    "      \"tags\": [\"needs:macoss\"]\n    }\n  }\n}\n"
                ),
                6,
            ),
        }
    }
}

#[test]
fn a_misspelt_tag_is_annotated_in_the_turbo_json_that_writes_it() {
    check!()
        .exhaustive()
        .with_type::<PlaceHome>()
        .for_each(|home| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let caps = "capabilities:\n  macos: { host: true }\n";
            case.write(".github/turboshard.yml", &format!("{CONFIG}{caps}"))?;
            let (path, text, line) = home.to_file_place();
            case.write(path, text)?;
            let failure = case.attempt_plan(&PlanSetup::for_run(1))?.err();
            let expected = (
                Some(String::from(path)),
                Some(SourceLine(line)),
                Some(SourceColumn(16)),
            );
            let Some(PlanCommandError::Tagged(problem)) = failure else {
                return Err(Failure::msg("no tag problem"));
            };
            let first = DiagnosticReport(&problem)
                .to_annotations()
                .into_iter()
                .next()
                .ok_or_else(|| Failure::msg("no annotation"))?;
            let placed = (first.file, first.line, first.col);
            assert_eq!(placed, expected, "{problem:?}");
            let hint = String::from("did you mean `macos`?");
            assert_eq!(problem.help, Some(hint));
            Ok::<(), Failure>(())
        });
}
