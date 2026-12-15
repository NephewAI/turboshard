//! The plan stored in the GitHub Actions cache, through the runner's cache
//! service.

use eyre::WrapErr as _;
use opendal_core::{ErrorKind, HttpTransporter, OperationContext, Operator};
use opendal_http_transport_reqwest::ReqwestTransport;
use opendal_service_ghac::Ghac;
use secrecy::ExposeSecret as _;
use serde::Serialize;
use serde::de::DeserializeOwned;
use turboshard_turbo::RunKey;

use crate::environment::ActionsCacheCredentials;

/// # Actions Plan Cache
///
/// Stores and reads plans as entries of the GitHub Actions cache, one per plan
/// step and run attempt. An entry is visible to the jobs of the run that wrote
/// it and
/// cannot be overwritten.
#[derive(Debug, Clone)]
pub(crate) struct ActionsPlanCache {
    /// The cache service client.
    operator: Operator,
}

impl ActionsPlanCache {
    /// Connects to the cache service that `credentials` name.
    pub(crate) fn connect(
        credentials: &ActionsCacheCredentials,
    ) -> eyre::Result<Self> {
        let service = Ghac::default()
            .endpoint(&credentials.endpoint)
            .runtime_token(credentials.token.expose_secret());
        let transport = HttpTransporter::new(ReqwestTransport::default());
        let context = OperationContext::new().with_http_transport(transport);
        let operator = Operator::new(service)
            .wrap_err("couldn't set up the GitHub Actions cache client")?
            .with_context(context);
        Ok(Self { operator })
    }

    /// Names the cache entry of a plan step's plan.
    fn name_entry(key: &RunKey) -> String {
        format!("turboshard-plan-{}", key.derive_plan_hash())
    }

    /// Stores the plan as JSON under the run attempt's entry.
    pub(crate) async fn put_plan<Plan: Serialize + Sync>(
        &self,
        key: &RunKey,
        plan: &Plan,
    ) -> eyre::Result<()> {
        let text = serde_json::to_vec(plan)?;
        let written = self.operator.write(&Self::name_entry(key), text).await;
        written
            .map(drop)
            .wrap_err("the cache service refused the plan")
    }

    /// Reads the plan that a run attempt stored; `None` means the cache holds
    /// no entry for it.
    pub(crate) async fn read_plan<Plan: DeserializeOwned>(
        &self,
        key: &RunKey,
    ) -> eyre::Result<Option<Plan>> {
        let read = self.operator.read(&Self::name_entry(key)).await;
        let found = read
            .map(Some)
            .or_else(|error| {
                (error.kind() == ErrorKind::NotFound)
                    .then_some(None)
                    .ok_or(error)
            })
            .wrap_err("the cache service failed")?;
        Ok(found
            .map(|bytes| serde_json::from_slice(&bytes.to_vec()))
            .transpose()?)
    }
}
