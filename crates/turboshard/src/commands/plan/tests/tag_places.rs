//! A misspelt tag is annotated in the turbo.json that writes it.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CONFIG, Case, Failure, Setup, Workspace};
use crate::actions::protocol::{Column, Line, SourcePath};
use crate::commands::PlanFailure;
use crate::exit::{Classified, Location};

/// Which turbo.json writes the misspelt tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Home {
    /// The package's, which extends the root's.
    Package,
    /// The root's.
    Root,
}

impl Home {
    /// The file, its text, and the line its tag is on, at column 16.
    const fn file(self) -> (&'static str, &'static str, u32) {
        match self {
            Self::Package => (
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
    check!().exhaustive().with_type::<Home>().for_each(|home| {
        let case = Case::open(&Workspace::single())?;
        let caps = "capabilities:\n  macos: { host: true }\n";
        case.write(".github/turboshard.yml", &format!("{CONFIG}{caps}"))?;
        let (path, text, line) = home.file();
        case.write(path, text)?;
        let failure = case.attempt(&Setup::run(1)).err();
        let expected = Location {
            file: SourcePath::from(path),
            line: Line(line),
            column: Column(16),
        };
        let located = failure.as_ref().and_then(Classified::location);
        assert_eq!(located, Some(expected), "{failure:?}");
        let Some(PlanFailure::Tagged(problem)) = failure else {
            return Err(Failure::Missing("a tag problem"));
        };
        assert_eq!(problem.near.as_ref().map(AsRef::as_ref), Some("macos"));
        Ok::<(), Failure>(())
    });
}
