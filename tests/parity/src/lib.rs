//! The shared walk against turbo's stock walk.

mod compare;
mod corpus;
mod error;
mod key;
mod tree;

pub use compare::{Agreement, Comparison};
pub use corpus::ParityCase;
pub use error::ParityError;
pub use key::{InputKey, Pattern};
pub use tree::{FixtureTree, FixtureWorkspace};

#[cfg(test)]
mod tests;
