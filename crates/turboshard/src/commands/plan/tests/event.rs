//! The event payload's default branch and base.

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use serde_json::{Value, json};

use crate::commands::plan::github::EventFile;

/// A part an event payload may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum EventPart {
    /// The repository, with its default branch.
    Repository,
    /// A pull request, with its base.
    Pull,
    /// A queue entry, with its base.
    Queue,
}

/// What an event payload holds.
#[derive(Debug, Clone, TypeGenerator)]
struct EventPayload(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] Vec<EventPart>,
);

impl EventPart {
    /// The part as the event file holds it.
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
    /// The payload as the event file holds it.
    fn to_json_value(&self) -> Value {
        let parts = self.0.iter().map(|part| part.to_json_entry());
        let named = parts.map(|(name, body)| (name.to_owned(), body));
        Value::Object(named.collect())
    }

    /// The base the event should give: the pull request's, else the queue's.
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
