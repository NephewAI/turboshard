//! The properties that local action references stay in the repository and
//! remote ones are pinned.

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use gix_hash::ObjectId;

use super::ActionRef;
use crate::ActionRefError;

/// One component of a path that a test writes.
#[derive(Debug, TypeGenerator)]
enum PathPart {
    /// An ordinary directory or file name.
    Name(#[generator(crate::generated_text::generate_text())] String),
    /// The component `..`, which climbs out of a directory.
    Up,
    /// The component `.`, which stays in the same directory.
    Here,
}

impl PathPart {
    /// Returns the component as the test writes it.
    fn as_written(&self) -> &str {
        match self {
            Self::Name(name) => name,
            Self::Up => "..",
            Self::Here => ".",
        }
    }
}

/// A path that a test writes, which may start at the root.
#[derive(Debug, TypeGenerator)]
struct PathCase {
    /// Whether the path starts at the root.
    rooted: bool,
    /// The components of the path, in order.
    parts: Vec<PathPart>,
}

impl PathCase {
    /// Returns the path as the test writes it.
    fn as_written(&self) -> String {
        let parts = self.parts.iter().map(PathPart::as_written);
        let joined = parts.collect::<Vec<_>>().join("/");
        if self.rooted {
            format!("/{joined}")
        } else {
            joined
        }
    }

    /// Returns whether the path starts at the root or climbs out of its
    /// directory.
    fn is_outside_repository(&self) -> bool {
        self.rooted
            || self.parts.iter().any(|part| matches!(part, PathPart::Up))
    }
}

#[test]
fn a_path_is_outside_the_repository_when_it_roots_or_climbs() {
    check!().with_type::<PathCase>().for_each(|case| {
        let text = case.as_written();
        assert_eq!(
            ActionRef::is_outside_repository(&text),
            case.is_outside_repository(),
            "{text}"
        );
    });
}

/// The owner, repository and commit of a remote action, where the owner and
/// repository may be empty.
#[derive(Debug, TypeGenerator)]
struct RemoteCase {
    /// The owner of the repository, which may be empty.
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=2))]
    owner: String,
    /// The name of the repository, which may be empty.
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=2))]
    repo: String,
    /// The commit that the action is pinned to.
    #[generator(crate::generated_text::generate_commit_sha())]
    sha: ObjectId,
}

#[test]
fn a_remote_action_needs_a_named_owner_and_repo_and_a_sha() {
    check!().with_type::<RemoteCase>().for_each(|case| {
        let text = format!("{}/{}@{}", case.owner, case.repo, case.sha);
        let named = !case.owner.is_empty() && !case.repo.is_empty();
        assert_eq!(text.parse::<ActionRef>().is_ok(), named, "{text}");
    });
}

#[test]
fn an_action_reads_back_as_written_and_a_tag_is_refused() {
    check!().with_type::<ActionRef>().for_each(|action| {
        let written = action.to_string();
        assert_eq!(&written.parse::<ActionRef>()?, action);
        if let ActionRef::Remote { sha, .. } = action {
            let tagged = written.replace(&sha.to_string(), "v4");
            assert!(tagged.parse::<ActionRef>().is_err(), "{tagged}");
        }
        Ok::<(), ActionRefError>(())
    });
}

#[test]
fn a_local_action_reads_the_same_from_dot_slash_and_dollar_slash() {
    check!()
        .with_generator(crate::generated_text::generate_text())
        .for_each(|path| {
            let dotted = format!("./{path}").parse::<ActionRef>()?;
            let dollar = format!("$/{path}").parse::<ActionRef>()?;
            assert_eq!(dotted, dollar);
            assert_eq!(dotted, ActionRef::Local(path.clone()));
            assert_eq!(dotted.to_string(), format!("./{path}"));
            Ok::<(), ActionRefError>(())
        });
}
