//! Joining the routing classes of a job group whose work fills fewer runners
//! than it has classes.

use super::group_load::GroupLoad;
use super::group_wants::GroupWants;
use crate::request::plan::PlanRequest;
use crate::runners::routing::RoutingClass;

/// The positions of two classes that can join, the first one first.
type ClassPair = (usize, usize);

impl RoutingClass {
    /// Joins classes that share a pool, the shortest two first, until each
    /// group has no more classes than the runners its work fills. Every class
    /// needs a runner of its own, so a small class would cost a whole runner.
    pub(crate) fn join_small_classes(
        classes: Vec<Self>,
        request: &PlanRequest,
    ) -> Vec<Self> {
        let wants = GroupLoad::count_filled_runners(&classes, request);
        let most = classes.len();
        (0..most)
            .try_fold(classes, |held, _| {
                Self::join_next(&held, &wants).ok_or(held)
            })
            .unwrap_or_else(|held| held)
    }

    /// Joins one pair, or gives `None` when no group has a pair to join.
    fn join_next(classes: &[Self], wants: &GroupWants) -> Option<Vec<Self>> {
        let (one, other) = Self::find_shortest_pair(classes, wants)?;
        let joined = classes.get(one)?.join_class(classes.get(other)?);
        let rest = classes.iter().enumerate();
        let rest = rest.filter(|(at, _)| *at != one && *at != other);
        let mut held: Vec<Self> = rest
            .map(|(_, class)| class.clone())
            .chain(std::iter::once(joined))
            .collect();
        held.sort_by_key(|class| class.pools.len());
        Some(held)
    }

    /// Finds the two classes with the least work among those that can join in
    /// a group with more classes than wanted runners.
    fn find_shortest_pair(
        classes: &[Self],
        wants: &GroupWants,
    ) -> Option<ClassPair> {
        let has_spare = |class: &Self| {
            let own = classes.iter().filter(|c| c.group == class.group);
            wants
                .get(&class.group)
                .is_some_and(|want| own.count() > *want)
        };
        let ones = classes.iter().enumerate();
        ones.filter(|(_, one)| has_spare(one))
            .flat_map(|(at, one)| {
                let others =
                    classes.iter().enumerate().skip(at.saturating_add(1));
                others.filter(|(_, other)| one.can_join(other)).map(
                    move |(to, other)| {
                        let time = one.duration.saturating_add(other.duration);
                        (time, (at, to))
                    },
                )
            })
            .min()
            .map(|(_, pair)| pair)
    }

    /// Whether both classes lie in one group and may use one pool.
    fn can_join(&self, other: &Self) -> bool {
        self.group == other.group
            && self.pools.iter().any(|at| other.pools.contains(at))
    }

    /// Builds the class of the units of both, which may use the pools that
    /// both may use.
    fn join_class(&self, other: &Self) -> Self {
        let mut units = [self.units.as_slice(), &other.units].concat();
        units.sort_unstable();
        let pools = self.pools.iter().copied();
        Self {
            group: self.group.clone(),
            units,
            pools: pools.filter(|at| other.pools.contains(at)).collect(),
            duration: self.duration.saturating_add(other.duration),
            longest: self.longest.max(other.longest),
            ram_time: self.ram_time.saturating_add(other.ram_time),
        }
    }
}
