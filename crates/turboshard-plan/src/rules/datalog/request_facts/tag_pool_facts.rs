//! Datalog facts read from task tags, runner pools and the unit rules.

use std::time::Duration;

use crate::names::CapName;
use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::PlanRules;
use crate::runners::pool::RunnerPool;
use crate::tasks::tag::TaskTag;

/// Selects which of a pool's capability lists to read, such as `has` or
/// `refuses`.
type CapList = fn(&RunnerPool) -> &[CapName];

impl PlanRules {
    /// Adds facts for the tags that name needs and pins, and for the unit
    /// rules.
    pub(super) fn with_tags(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tags = prepared.list_positioned_tags();
        let limit = request.units.shared_prerequisite_seconds;
        Self {
            need_tag: tags
                .iter()
                .filter_map(|(at, tag)| match tag {
                    TaskTag::Needs(name) => Some((*at, name.clone())),
                    _ => None,
                })
                .collect(),
            requested_pin: tags
                .iter()
                .filter_map(|(at, tag)| match tag {
                    TaskTag::Pool(name) => {
                        Some((*at, request.pool_index(name)?))
                    }
                    _ => None,
                })
                .collect(),
            shared_threshold: (limit > Duration::ZERO)
                .then_some((limit,))
                .into_iter()
                .collect(),
            package_rule: vec![(request.units.same_package,)],
            ..self
        }
    }

    /// Adds facts for the pools, for the host capabilities and for what each
    /// pool offers or refuses.
    pub(super) fn with_pools(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let pools = || request.pools.iter().enumerate();
        let names = request.capabilities.capability_names();
        let offered = |list: CapList| {
            let offers = pools().flat_map(move |(at, pool)| {
                list(pool).iter().map(move |cap| (at, cap.clone()))
            });
            offers.collect()
        };
        Self {
            host_cap: names
                .into_iter()
                .filter(|name| prepared.request.capabilities.is_host(name))
                .map(|name| (name,))
                .collect(),
            pool_at: pools().map(|(at, _)| (at,)).collect(),
            pool_has: offered(|pool| pool.has.as_slice()),
            pool_refuses: offered(|pool| pool.refuses.as_slice()),
            ..self
        }
    }
}
