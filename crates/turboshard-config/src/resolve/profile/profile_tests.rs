//! The property that a selected profile yields its pools, fleet probes and the
//! effective maximum.

use bolero::check;
use turboshard_plan::{FleetKind, MaxRunners, ProfileName};

use crate::RawConfig;
use crate::lib_tests::helpers::config_cases::CaseError;

#[test]
fn a_selected_profile_gives_its_pools_fleets_and_max() {
    check!()
        .with_type::<(RawConfig, ProfileName, Option<MaxRunners>)>()
        .for_each(|(raw, profile, max)| {
            let Some(loaded) = raw.load_case()? else {
                return Ok(());
            };
            let Ok(picked) = loaded.config.select_profile(profile, *max) else {
                return Ok(());
            };
            let listed = loaded.config.profiles.get(profile);
            let mut names: Vec<_> =
                listed.ok_or(CaseError::Missing)?.iter().collect();
            let mut seen = std::collections::BTreeSet::new();
            names.retain(|name| seen.insert(*name));
            let chosen: Vec<_> = picked.pools.iter().map(|p| &p.name).collect();
            assert_eq!(chosen, names);
            for pool in &picked.pools {
                let own =
                    raw.pools.get(&pool.name).ok_or(CaseError::Missing)?;
                let fixed = pool.fleet == FleetKind::Fixed;
                assert_eq!(fixed, own.capacity.is_some());
                let probes =
                    picked.probes.iter().filter(|p| *p.pool == pool.name);
                assert_eq!(probes.count(), usize::from(fixed));
            }
            assert_eq!(picked.max, max.or(raw.max));
            assert_eq!(picked.wall_target, raw.wall_target_seconds);
            assert_eq!(picked.min_shard_work, raw.min_shard_seconds);
            Ok::<(), CaseError>(())
        });
}
