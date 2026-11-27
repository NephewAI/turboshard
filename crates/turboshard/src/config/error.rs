//! Everything that can be wrong with the config file, with where and the fix.

mod config;
mod guess;
mod place;
mod problems;
mod resolve;
mod said;

pub use config::ConfigError;
pub use place::Place;
pub use problems::Problems;
pub use resolve::{PoolList, ResolveError};

#[cfg(test)]
mod tests;
