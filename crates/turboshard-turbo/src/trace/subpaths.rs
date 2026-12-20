//! The subpath tables of a manifest's `exports` and `imports`, which a later
//! manifest may extend without changing what an existing specifier resolves
//! to.

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::cache::hash::hash_parts;

/// The wildcard that makes a subpath key a pattern.
const PATTERN_MARK: char = '*';

/// Stands for a table of subpaths in the hash of the other fields.
const SUBPATHS_MARK: &str = "\0subpaths";

/// One subpath key with a hash of the target it maps to.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
struct Subpath(String, String);

/// # Subpaths
///
/// The keys of an `exports` or `imports` table whose keys are all subpaths,
/// each with a hash of its target, sorted by key.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub(super) struct Subpaths(
    #[generator(bolero_generator::produce::<Vec<_>>().with().len(0usize..=2))]
    Vec<Subpath>,
);

impl Subpaths {
    /// Reads the table `value`, when it is an object whose keys all start
    /// with `sigil`; other values, such as conditions, give `None`.
    pub(super) fn read_subpaths(value: &Value, sigil: char) -> Option<Self> {
        let table = value.as_object()?;
        table.keys().all(|key| key.starts_with(sigil)).then(|| {
            let mut entries: Vec<Subpath> = table
                .iter()
                .map(|(key, target)| {
                    Subpath(
                        key.clone(),
                        hash_parts(&["subpath", &target.to_string()]),
                    )
                })
                .collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            Self(entries)
        })
    }

    /// Splits the field `name` of a manifest into its subpaths, when it is a
    /// table of them, and what stands for the field in the hash of the other
    /// fields: nothing when it is absent, a mark for a table of subpaths and
    /// the value itself otherwise.
    pub(super) fn split_field(
        fields: &Map<String, Value>,
        name: &str,
        sigil: char,
    ) -> (Self, Option<Value>) {
        let table = fields
            .get(name)
            .and_then(|value| Self::read_subpaths(value, sigil));
        let stand_in = fields.get(name).map(|value| {
            table.as_ref().map_or_else(
                || value.clone(),
                |_| Value::String(SUBPATHS_MARK.to_owned()),
            )
        });
        (table.unwrap_or_default(), stand_in)
    }

    /// Whether the table is empty.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether `now` keeps every subpath with the same target and adds only
    /// keys that are not patterns, none of which can shadow a pattern this
    /// table already holds.
    pub(super) fn is_grown_into(&self, now: &Self) -> bool {
        self.0.iter().all(|kept| now.0.contains(kept))
            && now
                .0
                .iter()
                .filter(|added| !self.0.iter().any(|kept| kept.0 == added.0))
                .all(|added| {
                    !added.0.contains(PATTERN_MARK)
                        && !self
                            .0
                            .iter()
                            .any(|kept| kept.0.contains(PATTERN_MARK))
                })
    }
}
