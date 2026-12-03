//! The facts needs, pins and eligibility read: tags, pools and unit rules.

use crate::duration::DurationMillis;
use crate::names::CapName;
use crate::plan_rules::PlanRules;
use crate::prepared_request::PreparedRequest;
use crate::runner_pool::RunnerPool;
use crate::task_tag::TaskTag;

/// Which of a pool's capability lists to read.
type CapList = fn(&RunnerPool) -> &[CapName];

impl PlanRules {
    /// The tags that name needs and pins, and the unit rules.
    pub(super) fn with_tags(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tags = prepared.list_positioned_tags();
        let limit = request.units.shared_prerequisite_seconds;
        let limit = DurationMillis::from(limit);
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
            shared_threshold: (limit.0 > 0)
                .then_some((limit,))
                .into_iter()
                .collect(),
            package_rule: vec![(request.units.same_package,)],
            ..self
        }
    }

    /// The pools, the hosts among the capabilities, and what pools offer.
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
                .filter(|name| prepared.is_host(name))
                .map(|name| (name,))
                .collect(),
            pool_at: pools().map(|(at, _)| (at,)).collect(),
            pool_has: offered(|pool| pool.has.as_slice()),
            pool_refuses: offered(|pool| pool.refuses.as_slice()),
            ..self
        }
    }
}
