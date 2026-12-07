//! The remote cache turbo's run builder set up, and what turboshard stores.

mod artifact;
mod batched;
mod failed;
mod hash;
mod key;
mod lookup;
#[cfg(feature = "mock")]
mod mock;
mod remote;
mod stored;

pub use failed::FailedRecord;
pub use key::RunKey;
pub use lookup::CacheLookup;
#[cfg(feature = "mock")]
pub use mock::CacheMock;
pub use remote::RemoteCache;

#[cfg(test)]
mod tests;
