//! The remote cache turbo's run builder set up: hit lookups, plan.json and failed lists.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use futures::{StreamExt, stream};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};
use turborepo_api_client::APIClient;
use turborepo_cache::{AsyncCache, LazyScmState};
use turborepo_run_opts::ExecutionSelector;
use turboshard_plan::{CacheState, Milliseconds, ShardName, TaskHash, TaskKey};

use crate::environment::{Repository, RunAttempt, RunId};
use crate::turbo::graph::GraphError;
use crate::turbo::settings::{RunSetup, TurboSettings};
use crate::turbo::version::LINKED;

/// Hashes per `POST /v8/artifacts`.
const BATCH: usize = 100;

/// Batches asked at once.
const IN_FLIGHT: usize = 16;

/// The value file inside each artifact.
const PLAN_FILE: &str = "plan.json";

/// The value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.ndjson";

text_type!(
    /// What the cache or the disk said when a value wouldn't store or load.
    Cause
);

text_type!(
    /// A hex artifact hash derived from a run, an attempt and a shard.
    ArtifactHash
);

/// Why a value couldn't be stored or read.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// The remote cache could not be set up.
    #[error("couldn't set up the remote cache: {0}")]
    Setup(Cause),
    /// The cache refused or lost the value.
    #[error("the remote cache failed: {0}")]
    Cache(Cause),
    /// The staged file could not be written or read.
    #[error("couldn't stage the value: {0}")]
    Stage(Cause),
    /// The value is not the JSON this build writes.
    #[error("the stored value doesn't parse: {0}")]
    Value(Cause),
}

impl CacheError {
    /// A setup failure from `error`.
    fn setup(error: &impl std::fmt::Display) -> Self {
        Self::Setup(Cause::from(error.to_string()))
    }

    /// A cache failure from `error`.
    fn cache(error: &impl std::fmt::Display) -> Self {
        Self::Cache(Cause::from(error.to_string()))
    }

    /// A staging failure from `error`.
    fn stage(error: &impl std::fmt::Display) -> Self {
        Self::Stage(Cause::from(error.to_string()))
    }
}

/// Where turbo's API lives, and how long it waits.
struct Endpoint<'a>(&'a turborepo_types::APIClientOpts);

impl Endpoint<'_> {
    /// The API client those options describe.
    fn client(&self) -> Result<APIClient, CacheError> {
        let opts = self.0;
        let seconds =
            |seconds: u64| (seconds > 0).then(|| Duration::from_secs(seconds));
        APIClient::new(
            &opts.api_url,
            seconds(opts.timeout),
            seconds(opts.upload_timeout),
            LINKED,
            opts.preflight,
        )
        .map_err(|error| CacheError::setup(&error))
    }
}

/// A directory the values are staged in before turbo packs and uploads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staging(pub PathBuf);

/// One run attempt of a repository.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunKey {
    /// The repository, `owner/name`.
    pub repository: Repository,
    /// The workflow run.
    pub run: RunId,
    /// The attempt.
    pub attempt: RunAttempt,
}

/// Whether a value reached the cache; a failed store is a warning, never an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    /// Handed to turbo's cache.
    Queued,
    /// Not stored; a warning says why.
    Warned,
}

/// What the cache holds for one hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lookup {
    /// Cached, with the task's recorded duration.
    Hit(Milliseconds),
    /// Not cached, or the lookup failed, which turbo answers the same way.
    Miss,
}

/// The answer for every hash asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answers(pub BTreeMap<TaskHash, Lookup>);

/// One failed task, as the shard's run summary and log tell it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TypeGenerator,
)]
pub struct FailedRecord {
    /// The record's format version.
    pub version: RecordVersion,
    /// The task.
    pub task: TaskKey,
    /// Its hash, when turbo had one.
    pub hash: Option<TaskHash>,
    /// The shard.
    pub shard: ShardName,
    /// The first error line of its log.
    pub error: ErrorLine,
    /// Its exit code, when it ran.
    pub exit: Option<ExitStatus>,
}

/// The format version of a failed record.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    serde::Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RecordVersion(pub u8);

/// A task's exit code.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    serde::Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct ExitStatus(pub i32);

text_type!(
    /// The first line of a failed task's log that looks like an error.
    ErrorLine
);

/// A shard's failed tasks, stored as `failed.ndjson`.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct FailedList(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub  Vec<FailedRecord>,
);

impl FailedList {
    /// One JSON object per line.
    fn to_ndjson(&self) -> Result<String, CacheError> {
        let lines = self.0.iter().map(serde_json::to_string);
        let lines: Result<Vec<_>, _> = lines.collect();
        let lines = lines
            .map_err(|error| CacheError::Value(error.to_string().into()))?;
        Ok(lines.join("\n"))
    }

    /// Reads one JSON object per line.
    fn from_ndjson(text: &str) -> Result<Self, CacheError> {
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        let records: Result<Vec<FailedRecord>, _> =
            lines.map(serde_json::from_str).collect();
        let records = records
            .map_err(|error| CacheError::Value(error.to_string().into()))?;
        Ok(Self(records))
    }
}

impl Answers {
    /// The planner's view of each hash.
    #[must_use]
    pub fn states(&self) -> BTreeMap<TaskHash, CacheState> {
        let state = |lookup: &Lookup| match lookup {
            Lookup::Hit(_) => CacheState::Hit,
            Lookup::Miss => CacheState::Miss,
        };
        self.0
            .iter()
            .map(|(hash, lookup)| (hash.clone(), state(lookup)))
            .collect()
    }

    /// The recorded duration of each hit.
    #[must_use]
    pub fn durations(&self) -> BTreeMap<TaskHash, Milliseconds> {
        let hit = |(hash, lookup): (&TaskHash, &Lookup)| match lookup {
            Lookup::Hit(duration) => Some((hash.clone(), *duration)),
            Lookup::Miss => None,
        };
        self.0.iter().filter_map(hit).collect()
    }
}

impl ArtifactHash {
    /// Sixteen hex characters from `parts`, the form turbo's own hashes take.
    fn of(parts: &[&str]) -> Self {
        let mut digest = Sha256::new();
        for part in parts {
            digest.update(part.as_bytes());
            digest.update([0]);
        }
        let mut hex = String::new();
        for byte in digest.finalize().iter().take(8) {
            write!(hex, "{byte:02x}").ok();
        }
        Self::from(hex)
    }
}

impl RunKey {
    /// The hash a plan is stored under.
    #[must_use]
    pub fn plan_hash(&self) -> ArtifactHash {
        ArtifactHash::of(&[
            "plan",
            self.repository.as_ref(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }

    /// The hash one shard's failed list is stored under.
    #[must_use]
    pub fn failed_hash(&self, shard: &ShardName) -> ArtifactHash {
        ArtifactHash::of(&[
            "failed",
            self.repository.as_ref(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            &shard.to_string(),
        ])
    }
}

/// The remote cache turbo's run builder set up from `TURBO_TOKEN`, `TURBO_TEAMID`, `TURBO_API` and `remoteCache`.
#[derive(Clone)]
pub struct RemoteCache {
    /// Turbo's cache: local first, then the remote.
    cache: AsyncCache,
    /// Where turbo restores what it fetches: the checkout, or the staging directory.
    root: AbsoluteSystemPathBuf,
    /// Where values are staged, when the command stores any.
    staging: Option<Staging>,
}

impl std::fmt::Debug for RemoteCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteCache")
            .field("staging", &self.staging)
            .finish_non_exhaustive()
    }
}

impl RemoteCache {
    /// Wraps the cache a built run holds.
    pub(crate) const fn from_run(
        cache: AsyncCache,
        root: AbsoluteSystemPathBuf,
    ) -> Self {
        Self {
            cache,
            root,
            staging: None,
        }
    }

    /// Stages stored values under `staging`, such as `RUNNER_TEMP`.
    #[must_use]
    pub fn staged_in(mut self, staging: Staging) -> Self {
        self.staging = Some(staging);
        self
    }

    /// Builds the cache from the `TURBO_*` values alone, in a tokio runtime.
    pub fn connect(
        settings: &TurboSettings,
        staging: Staging,
    ) -> Result<Self, CacheError> {
        let root = AbsoluteSystemPathBuf::try_from(staging.0.as_path())
            .map_err(|error| CacheError::setup(&error))?;
        let setup = RunSetup::new(
            root.clone(),
            settings.clone(),
            ExecutionSelector::default(),
        );
        let input = setup
            .input()
            .map_err(|error: GraphError| CacheError::setup(&error))?;
        let client = Endpoint(&input.opts.api_client_opts).client()?;
        let cache = AsyncCache::new(
            &input.opts.cache_opts,
            &root,
            input.api_auth.is_some().then_some(client),
            input.api_auth,
            None,
            LazyScmState::resolved(None),
        )
        .map_err(|error| CacheError::setup(&error))?;
        Ok(Self::from_run(cache, root).staged_in(staging))
    }

    /// Hit or miss for every hash once, in batches of 100, 16 at a time.
    pub async fn query(&self, hashes: &[TaskHash]) -> Answers {
        let unique: BTreeSet<&TaskHash> = hashes.iter().collect();
        let unique: Vec<String> =
            unique.into_iter().map(ToString::to_string).collect();
        let answers: BTreeMap<TaskHash, Lookup> =
            stream::iter(unique.chunks(BATCH))
                .map(|batch| self.ask(batch))
                .buffer_unordered(IN_FLIGHT)
                .flat_map(stream::iter)
                .collect()
                .await;
        let hit = |lookup: &Lookup| matches!(lookup, Lookup::Hit(_));
        if !answers.is_empty() && !answers.values().any(hit) {
            tracing::warn!(
                "no hash hit the remote cache: turbo's lookup turns a refused token or an outage into misses, so the plan can't tell which, and every task runs"
            );
        }
        Answers(answers)
    }

    /// One batch of hashes, answered from turbo's cache.
    async fn ask(&self, batch: &[String]) -> Vec<(TaskHash, Lookup)> {
        let hits = self.cache.batch_exists(batch).await;
        let lookup = |hit: Option<turborepo_cache::CacheHitMetadata>| {
            hit.map_or(Lookup::Miss, |hit| {
                Lookup::Hit(Milliseconds(hit.time_saved))
            })
        };
        let answers = hits.into_iter().map(lookup);
        batch
            .iter()
            .map(|hash| TaskHash::from(hash.as_str()))
            .zip(answers)
            .collect()
    }

    /// Stores this attempt's plan, for run, defer-to and later plans' weights.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Stored {
        let text = serde_json::to_string(plan)
            .map_err(|error| CacheError::Value(Cause::from(error.to_string())));
        self.store(&at.plan_hash(), PLAN_FILE, text).await
    }

    /// The plan a run attempt stored, if any.
    pub async fn plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, CacheError> {
        let Some(text) = self.load(&at.plan_hash(), PLAN_FILE).await? else {
            return Ok(None);
        };
        let plan = serde_json::from_str(&text).map_err(|error| {
            CacheError::Value(Cause::from(error.to_string()))
        })?;
        Ok(Some(plan))
    }

    /// Stores one shard's failed tasks, for gate and for a run that deferred to this one.
    pub async fn put_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
        failed: &FailedList,
    ) -> Stored {
        let text = failed.to_ndjson();
        self.store(&at.failed_hash(shard), FAILED_FILE, text).await
    }

    /// One shard's failed tasks, if it stored any.
    pub async fn failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
    ) -> Result<Option<FailedList>, CacheError> {
        let hash = at.failed_hash(shard);
        let Some(text) = self.load(&hash, FAILED_FILE).await? else {
            return Ok(None);
        };
        FailedList::from_ndjson(&text).map(Some)
    }

    /// Waits for every upload turbo started, which must happen before the process exits.
    pub async fn finish(&self) -> Result<(), CacheError> {
        self.cache
            .shutdown()
            .await
            .map_err(|error| CacheError::cache(&error))
    }

    /// Where a hash's value lives below a root: under turbo's own `.turbo` directory.
    fn relative(hash: &ArtifactHash, file: &str) -> String {
        format!(".turbo/turboshard/{hash}/{file}")
    }

    /// The staging directory.
    fn staging(&self) -> Result<&Staging, CacheError> {
        self.staging.as_ref().ok_or_else(|| {
            CacheError::Stage(Cause::from("no staging directory was given"))
        })
    }

    /// Stages `text` as `file` and hands it to turbo's cache, warning when that fails.
    async fn store(
        &self,
        hash: &ArtifactHash,
        file: &str,
        text: Result<String, CacheError>,
    ) -> Stored {
        match self.put(hash, file, text).await {
            Ok(()) => Stored::Queued,
            Err(error) => {
                tracing::warn!(
                    "couldn't store {file} in the remote cache: {error}"
                );
                Stored::Warned
            }
        }
    }

    /// The fallible half of [`Self::store`].
    async fn put(
        &self,
        hash: &ArtifactHash,
        file: &str,
        text: Result<String, CacheError>,
    ) -> Result<(), CacheError> {
        let relative = Self::relative(hash, file);
        let staging = &self.staging()?.0;
        let path = staging.join(&relative);
        let directory = path.parent().unwrap_or(staging);
        tokio::fs::create_dir_all(directory)
            .await
            .map_err(|error| CacheError::stage(&error))?;
        tokio::fs::write(&path, text?)
            .await
            .map_err(|error| CacheError::stage(&error))?;
        let anchor = AbsoluteSystemPathBuf::try_from(staging.as_path())
            .map_err(|error| CacheError::stage(&error))?;
        let name = AnchoredSystemPathBuf::from_raw(&relative)
            .map_err(|error| CacheError::stage(&error))?;
        self.cache
            .put(anchor, hash.to_string(), vec![name], 0)
            .await
            .map_err(|error| CacheError::cache(&error))
    }

    /// The text of `file` in artifact `hash`, read from below the root.
    async fn load(
        &self,
        hash: &ArtifactHash,
        file: &str,
    ) -> Result<Option<String>, CacheError> {
        let fetched = self
            .cache
            .fetch(&self.root, hash.as_ref())
            .await
            .map_err(|error| CacheError::cache(&error))?;
        if fetched.is_none() {
            return Ok(None);
        }
        let path = self.root.as_std_path().join(Self::relative(hash, file));
        let text = tokio::fs::read_to_string(&path)
            .await
            .map_err(|error| CacheError::stage(&error));
        if let Some(directory) = path.parent() {
            tokio::fs::remove_dir_all(directory).await.ok();
        }
        text.map(Some)
    }
}

#[cfg(test)]
mod tests;
