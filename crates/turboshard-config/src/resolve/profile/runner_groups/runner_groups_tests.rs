//! The properties of the runner groups that a run chooses.

use bolero::check;
use turboshard_plan::ProfileName;

use super::RunnerGroups;
use crate::RawConfig;
use crate::lib_tests::helpers::config_cases::CaseError;

#[test]
fn a_run_keeps_its_groups_pools_and_every_pool_without_a_group() {
    check!()
        .with_type::<(RawConfig, ProfileName, RunnerGroups)>()
        .for_each(|(raw, profile, groups)| {
            let Some(loaded) = raw.load_case()? else {
                return Ok(());
            };
            let Ok(all) = loaded.config.select_profile(profile, None) else {
                return Ok(());
            };
            let kept = all.clone().with_runner_groups(groups);
            for pool in &all.pools {
                let own = pool.shard.time_factor;
                let mut counted = all.list_group_pools();
                let factor = counted
                    .find(|(name, _)| **name == pool.name)
                    .map_or(Some(own), |(_, group)| {
                        let choice = groups.find_choice(group)?;
                        Some(choice.factor.unwrap_or(own))
                    });
                let mut left = kept.pools.iter();
                let left = left.find(|each| each.name == pool.name);
                assert_eq!(left.map(|each| each.shard.time_factor), factor);
            }
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_run_counts_the_fleets_of_each_listed_group_that_is_known() {
    check!()
        .with_type::<(RawConfig, ProfileName, RunnerGroups)>()
        .for_each(|(raw, profile, groups)| {
            let Some(loaded) = raw.load_case()? else {
                return Ok(());
            };
            let Ok(all) = loaded.config.select_profile(profile, None) else {
                return Ok(());
            };
            let kept = all.clone().with_runner_groups(groups);
            let counted: Vec<_> = all
                .list_group_pools()
                .filter(|(_, group)| groups.find_choice(group).is_some())
                .collect();
            assert!(kept.list_group_pools().eq(counted.iter().copied()));
            let unknown: Vec<_> = all.list_unknown_groups(groups).collect();
            for choice in &groups.0 {
                let is_counted =
                    counted.iter().any(|(_, group)| *group == choice.name);
                assert_ne!(is_counted, unknown.contains(&&*choice.name));
            }
            Ok::<(), CaseError>(())
        });
}
