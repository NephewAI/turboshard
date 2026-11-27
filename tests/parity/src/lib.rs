//! The shared walk against turbo's stock walk.

mod catalog;
mod compare;
mod corpus;
mod entry;
mod error;
mod handmade;
mod key;
mod layout;
mod names;
mod origin;
mod pattern;
mod probe;
mod repo;
mod subject;
mod tree;
mod walk;

pub use compare::{Agreement, Comparison};
pub use corpus::ParityCase;
pub use entry::{Entry, Kind};
pub use error::ParityError;
pub use key::InputKey;
pub use names::{Leaf, Segment};
pub use pattern::Pattern;
pub use probe::{Outcome, Probe};
pub use repo::Defaults;
pub use tree::{FixtureTree, FixtureWorkspace, Ignore};

#[cfg(test)]
mod tests;
