//! The remote cache turbo's run builder set up, and what turboshard stores.

mod answers;
mod artifact;
mod artifact_hash;
mod batches;
mod endpoint;
mod error;
mod failed_list;
mod failed_record;
mod lookup;
mod record_fields;
mod remote;
mod run_key;
mod staged;
mod staging;
mod stored;
mod values;

pub use answers::Answers;
pub use artifact_hash::ArtifactHash;
pub use error::{CacheError, Cause};
pub use failed_list::FailedList;
pub use failed_record::FailedRecord;
pub use lookup::Lookup;
pub use record_fields::{ErrorLine, ExitStatus, RecordVersion};
pub use remote::RemoteCache;
pub use run_key::RunKey;
pub use staging::Staging;
pub use stored::Stored;

#[cfg(test)]
mod tests;
