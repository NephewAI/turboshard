//! The Actions cache service (its v1 protocol) that a case's slice of the
//! mock server speaks.

use httpmock::{Method, Mock};

use super::mock_github::MockGithub;

/// The runtime token that the cases' steps carry.
pub(crate) const RUNTIME_TOKEN: &str = "runtime-token";

/// The cache entry id that a reservation answers with.
const ENTRY_ID: u64 = 5;

/// The three requests that store an entry: reserve, upload and commit.
pub(crate) struct StoreMocks {
    /// Reserves the entry.
    pub(crate) reserve: Mock<'static>,
    /// Receives the bytes of the entry.
    pub(crate) upload: Mock<'static>,
    /// Commits the entry.
    pub(crate) commit: Mock<'static>,
}

impl MockGithub {
    /// Gives the variables that a JavaScript action's step has for the case's
    /// cache service.
    pub(crate) fn actions_cache_values(self) -> Vec<(String, String)> {
        let url = format!("{}/{}", Self::base_url(), self.owner());
        [
            ("ACTIONS_CACHE_URL", url),
            ("ACTIONS_RUNTIME_TOKEN", RUNTIME_TOKEN.to_owned()),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
    }

    /// Gives the path of the case's cache service API.
    fn actions_cache_path(self, tail: &str) -> String {
        format!("/{}/_apis/artifactcache{tail}", self.owner())
    }

    /// Serves the requests that store an entry. The upload accepts only a body
    /// with `marker` in it.
    pub(crate) fn serve_actions_cache_store(self, marker: &str) -> StoreMocks {
        self.serve_actions_cache_store_named("", marker)
    }

    /// Serves the requests that store an entry as
    /// [`Self::serve_actions_cache_store`] does, where the reservation
    /// accepts only the entry named `name`.
    pub(crate) fn serve_actions_cache_store_named(
        self,
        name: &str,
        marker: &str,
    ) -> StoreMocks {
        let bearer = format!("Bearer {RUNTIME_TOKEN}");
        let entry = self.actions_cache_path(&format!("/caches/{ENTRY_ID}"));
        let reserve = Self::serve_route(
            Method::POST,
            &self.actions_cache_path("/caches"),
            |when, then| {
                when.header("authorization", &bearer).body_includes(name);
                then.status(201)
                    .json_body(serde_json::json!({ "cacheId": ENTRY_ID }));
            },
        );
        let upload = Self::serve_route(Method::PATCH, &entry, |when, then| {
            when.header("authorization", &bearer).body_includes(marker);
            then.status(204);
        });
        let commit = Self::serve_route(Method::POST, &entry, |when, then| {
            when.header("authorization", &bearer);
            then.status(204);
        });
        StoreMocks {
            reserve,
            upload,
            commit,
        }
    }

    /// Serves the lookup of an entry as a hit whose bytes are `plan`.
    pub(crate) fn serve_actions_cache_hit(self, plan: &str) -> Mock<'static> {
        let archive = format!("/{}/archive", self.owner());
        let location = format!("{}{archive}", Self::base_url());
        Self::serve_route(Method::GET, &archive, |_, then| {
            then.status(200).body(plan);
        });
        Self::serve_route(
            Method::GET,
            &self.actions_cache_path("/cache"),
            |when, then| {
                when.header("authorization", format!("Bearer {RUNTIME_TOKEN}"));
                then.status(200).json_body(
                    serde_json::json!({ "archiveLocation": location }),
                );
            },
        )
    }

    /// Serves the lookup of the entry named `name` as a hit whose bytes are
    /// `text`, and every other lookup as a miss.
    pub(crate) fn serve_actions_cache_entry(
        self,
        name: &str,
        text: &str,
    ) -> Mock<'static> {
        let archive = format!("/{}/archive", self.owner());
        let location = format!("{}{archive}", Self::base_url());
        Self::serve_route(Method::GET, &archive, |_, then| {
            then.status(200).body(text);
        });
        let lookup = Self::serve_route(
            Method::GET,
            &self.actions_cache_path("/cache"),
            |when, then| {
                when.query_param_includes("keys", name);
                then.status(200).json_body(
                    serde_json::json!({ "archiveLocation": location }),
                );
            },
        );
        self.serve_actions_cache_miss();
        lookup
    }

    /// Serves the lookup of an entry as a miss.
    pub(crate) fn serve_actions_cache_miss(self) -> Mock<'static> {
        Self::serve_route(
            Method::GET,
            &self.actions_cache_path("/cache"),
            |_, then| {
                then.status(204);
            },
        )
    }

    /// Serves the lookup of an entry as a failure of the service.
    pub(crate) fn serve_actions_cache_failure(self) -> Mock<'static> {
        Self::serve_route(
            Method::GET,
            &self.actions_cache_path("/cache"),
            |_, then| {
                then.status(500).body("the service is down");
            },
        )
    }
}
