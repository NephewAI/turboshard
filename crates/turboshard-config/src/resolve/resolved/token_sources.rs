//! The check that a fleet's token has one source.

use crate::error::ConfigError;
use crate::model::RawConfig;
use crate::resolve::source::{ConfigSource, KeyPath};

impl RawConfig {
    /// Refuses a pool whose capacity names both `token-env` and `token-from`,
    /// placing the error at the `token-from` key.
    pub(super) fn refuse_two_token_sources(
        self,
        source: &ConfigSource,
    ) -> Result<Self, ConfigError> {
        let both = self.pools.iter().find(|(_, pool)| {
            let capacity = pool.capacity.as_ref();
            capacity.is_some_and(|each| {
                each.token_env.is_some() && each.token_from.is_some()
            })
        });
        both.map(|(pool, _)| {
            let path = KeyPath::default()
                .with_key("pools")
                .with_key(pool.0.clone())
                .with_key("capacity")
                .with_key("token-from");
            source.build_syntax_error(
                format!(
                    "pool `{pool}` has `token-env` and `token-from`, \
                     and a probe uses one token"
                ),
                source.key_span_at(&path),
                Some(String::from("keep one of them")),
            )
        })
        .map_or(Ok(self), Err)
    }
}
