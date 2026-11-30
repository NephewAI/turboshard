//! Where turbo's API lives, and how long it waits.

use std::num::NonZeroU64;
use std::time::Duration;

use turborepo_api_client::APIClient;

use super::CacheError;
use crate::version::LINKED;

/// Where turbo's API lives, and how long it waits.
pub(super) struct ApiEndpoint<'a>(
    pub(super) &'a turborepo_types::APIClientOpts,
);

impl ApiEndpoint<'_> {
    /// The API client those options describe.
    pub(super) fn build_client(&self) -> Result<APIClient, CacheError> {
        let opts = self.0;
        let seconds = |seconds: u64| {
            NonZeroU64::new(seconds)
                .map(|seconds| Duration::from_secs(seconds.get()))
        };
        APIClient::new(
            &opts.api_url,
            seconds(opts.timeout),
            seconds(opts.upload_timeout),
            LINKED,
            opts.preflight,
        )
        .map_err(|error| CacheError::from_setup(&error))
    }
}
