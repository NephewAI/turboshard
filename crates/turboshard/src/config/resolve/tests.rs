use bolero::check;
use turboshard_plan::{Fleet, Max, PoolName, ProfileName};

use crate::config::RawConfig;
use crate::config::tests::support::CaseError;

#[test]
fn without_a_default_profile_it_holds_every_pool() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.profiles.remove(&ProfileName::from("default"));
        let Some(loaded) = raw.loaded()? else {
            return Ok(());
        };
        let every: Vec<PoolName> = raw.pools.keys().cloned().collect();
        let default = loaded.config.profiles.get(&ProfileName::from("default"));
        assert_eq!(default, Some(&every));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_selected_profile_gives_its_pools_fleets_and_max() {
    check!()
        .with_type::<(RawConfig, ProfileName, Option<Max>)>()
        .for_each(|(raw, profile, max)| {
            let Some(loaded) = raw.loaded()? else {
                return Ok(());
            };
            let Ok(selected) = loaded.config.select(profile, *max) else {
                assert!(!loaded.config.profiles.contains_key(profile));
                return Ok(());
            };
            let listed = loaded.config.profiles.get(profile);
            let mut names: Vec<_> =
                listed.ok_or(CaseError::Missing)?.iter().collect();
            let mut seen = std::collections::BTreeSet::new();
            names.retain(|name| seen.insert(*name));
            let chosen: Vec<_> =
                selected.pools.iter().map(|p| &p.name).collect();
            assert_eq!(chosen, names);
            for pool in &selected.pools {
                let own =
                    raw.pools.get(&pool.name).ok_or(CaseError::Missing)?;
                let fixed = pool.fleet == Fleet::Fixed;
                assert_eq!(fixed, own.capacity.is_some());
                let probes =
                    selected.probes.iter().filter(|p| p.pool == pool.name);
                assert_eq!(probes.count(), usize::from(fixed));
            }
            assert_eq!(selected.max, max.or(raw.max));
            Ok::<(), CaseError>(())
        });
}
