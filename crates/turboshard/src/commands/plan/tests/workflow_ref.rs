//! The workflow file a ref names.

use bolero::check;
use bolero_generator::{TypeGenerator, produce};

use crate::commands::plan::github::WorkflowHub;

/// The pieces of a workflow ref.
#[derive(Debug, Clone, TypeGenerator)]
struct WorkflowRefPieces {
    /// The owner.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    owner: String,
    /// The repository.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    repo: String,
    /// The workflow file.
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=3))]
    file: String,
    /// Whether the ref says another owner first.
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
            assert_eq!(
                found.map(|path| path.0),
                (!foreign).then_some(expected)
            );
        });
}
