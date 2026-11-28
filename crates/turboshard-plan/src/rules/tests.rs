//! Properties of the planner's rules.

mod joins;
mod support;
mod units;

use bolero::check;

use super::*;

#[test]
fn a_task_needs_its_tags_and_what_its_missed_prerequisites_need() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.clone().solve();
        let needs = |task: &TaskIx| {
            answers.needs.get(task).cloned().unwrap_or_default()
        };
        for (task, cap) in &facts.tagged {
            assert!(needs(task).contains(cap));
        }
        for (task, prerequisite) in &facts.missed {
            assert!(needs(prerequisite).is_subset(&needs(task)));
        }
    });
}

#[test]
fn every_need_traces_back_to_a_tag() {
    check!().with_type::<Facts>().for_each(|facts| {
        for (task, caps) in &facts.clone().solve().needs {
            for cap in caps {
                assert!(facts.traces(*task, *cap));
            }
        }
    });
}

#[test]
fn a_pool_is_eligible_exactly_when_it_has_every_host_need_and_refuses_none() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.clone().solve();
        for task in &facts.tasks {
            let needs = answers.needs.get(task).cloned().unwrap_or_default();
            let pins = answers.pinned.get(task).cloned().unwrap_or_default();
            for pool in &facts.pools {
                let has = needs
                    .iter()
                    .filter(|cap| facts.hosts.contains(cap))
                    .all(|cap| facts.has.contains(&(*pool, *cap)));
                let refuses = needs
                    .iter()
                    .any(|cap| facts.refuses.contains(&(*pool, *cap)));
                let pinned = pins.iter().all(|pin| pin == pool);
                let eligible = answers
                    .eligible
                    .get(task)
                    .is_some_and(|pools| pools.contains(pool));
                assert_eq!(eligible, has && !refuses && pinned);
            }
        }
    });
}

#[test]
fn the_rules_give_the_same_answer_whatever_order_the_facts_arrive_in() {
    check!()
        .with_type::<(Facts, u8)>()
        .for_each(|(facts, turn)| {
            assert_eq!(
                facts.clone().solve(),
                facts.shuffled(usize::from(*turn)).solve()
            );
        });
}
