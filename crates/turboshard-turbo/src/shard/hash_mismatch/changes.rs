//! The differences between the plan's hashes and the shard's, one entry for
//! each input file, environment variable or dependency that differs.

mod dependency_change;
mod difference;
mod env_change;
mod input_change;
mod part_change;

pub use self::dependency_change::DependencyChange;
pub use self::env_change::EnvChange;
pub use self::input_change::InputChange;
pub use self::part_change::{HashPart, PartChange};
