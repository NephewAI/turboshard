//! Everything that can be wrong with the config file, with where and the fix.

mod config;
mod guess;
mod problems;
mod resolve;
mod said;

pub use config::ConfigError;
pub use problems::Problems;
pub use resolve::{NameKind, UnknownName, Usage, WrittenName};

#[cfg(test)]
mod tests;
