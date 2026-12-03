//! Everything that can be wrong with the config file, with where and the fix.

mod config_error;
mod did_you_mean;
mod serde_message;
mod unknown_name;
mod unknown_names;

pub use config_error::ConfigError;
pub use unknown_name::{NameKind, UnknownNameError};
pub use unknown_names::UnknownNames;

#[cfg(test)]
mod tests;
