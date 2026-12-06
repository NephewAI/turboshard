//! Everything that can be wrong with the config file, with where and the fix.

mod config_error;
mod serde_message;
mod unknown_name;

pub use config_error::ConfigError;
pub use unknown_name::{NameKind, UnknownNameError};

#[cfg(test)]
mod tests;
