//! Local action refs stay in the repository; remote ones must be pinned.

use bolero::check;
use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use gix_hash::ObjectId;

use super::{ActionRef, ActionRefError};

/// One part of a path a test writes.
#[derive(Debug, TypeGenerator)]
enum PathPart {
    /// An ordinary name.
    Name(#[generator(crate::generate_text())] String),
    /// `..`, which climbs out of a directory.
    Up,
    /// `.`, which stays where it is.
    Here,
}

impl PathPart {
    /// The part as written.
    fn as_written(&self) -> &str {
        match self {
            Self::Name(name) => name,
            Self::Up => "..",
            Self::Here => ".",
        }
    }
}

/// A path a test writes, rooted or not.
#[derive(Debug, TypeGenerator)]
struct PathCase {
    /// Whether it starts at the root.
    rooted: bool,
    /// Its parts, in order.
    parts: Vec<PathPart>,
}

impl PathCase {
    /// The path as written.
    fn as_written(&self) -> String {
        let parts = self.parts.iter().map(PathPart::as_written);
        let joined = parts.collect::<Vec<_>>().join("/");
        if self.rooted {
            format!("/{joined}")
        } else {
            joined
        }
    }

    /// Whether the path starts at the root or climbs out of its directory.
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

/// A remote action's owner, repo and commit, where the names may be empty.
#[derive(Debug, TypeGenerator)]
struct RemoteCase {
    /// The owner, possibly empty.
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=2))]
    owner: String,
    /// The repository, possibly empty.
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=2))]
    repo: String,
    /// The commit it is pinned to.
    #[generator(produce::<[u8; 20]>().map_gen(ObjectId::from))]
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
fn a_sha_is_forty_hex_digits_and_nothing_else() {
    check!()
        .with_generator((0..45usize, produce::<bool>()))
        .exhaustive()
        .for_each(|(len, hex)| {
            let fill = if *hex { 'a' } else { 'g' };
            let text: String = std::iter::repeat_n(fill, *len).collect();
            let want = *hex && *len == 40;
            assert_eq!(text.parse::<ObjectId>().is_ok(), want, "{text}");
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
