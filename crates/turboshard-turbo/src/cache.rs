//! The remote cache that turbo's run builder sets up, and the plans and failed
//! lists that turboshard stores in it.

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
mod cache_tests;
