use crate::tests::support::{Budget, Cases};
use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{FleetKind, MaxRunners, PoolName, ProfileName};

use super::{Locator, Side};
use crate::config::span::SpanIndex;
use crate::config::tests::support::CaseError;
use crate::config::{RawConfig, SourceText};

#[test]
fn without_a_default_profile_it_holds_every_pool() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.profiles.remove(&ProfileName::from("default"));
        let every: Vec<PoolName> = raw.pools.keys().cloned().collect();
        let Some(loaded) = raw.loaded()? else {
            return Ok(());
        };
        let default = loaded.config.profiles.get(&ProfileName::from("default"));
        assert_eq!(default.map(|names| &**names), Some(&every));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_selected_profile_gives_its_pools_fleets_and_max() {
    check!()
        .with_type::<(RawConfig, ProfileName, Option<MaxRunners>)>()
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
                let fixed = pool.fleet == FleetKind::Fixed;
                assert_eq!(fixed, own.capacity.is_some());
                let probes =
                    selected.probes.iter().filter(|p| *p.pool == pool.name);
                assert_eq!(probes.count(), usize::from(fixed));
            }
            assert_eq!(selected.max, max.or(raw.max));
            Ok::<(), CaseError>(())
        });
}

/// A config, and more keys to append to each of its paths.
#[derive(Debug, TypeGenerator)]
struct Placing {
    /// The config the file holds.
    raw: RawConfig,
    /// The keys that make a path the file lacks.
    more: Vec<String>,
}

impl Placing {
    /// A path the file lacks is placed where its nearest path is.
    fn agrees(&self) -> Result<(), CaseError> {
        let file = String::from("c.yml");
        let text = SourceText::from(serde_yaml_ng::to_string(&self.raw)?);
        let spans = SpanIndex::from_yaml(&file, &text)?;
        let at = Locator {
            file: &file,
            text: &text,
            spans: &spans,
        };
        let none = SpanIndex::default();
        let bare = Locator { spans: &none, ..at };
        for (path, _) in spans.paths() {
            let deeper = self
                .more
                .iter()
                .fold(path.clone(), |built, key| built.key(key.as_str()));
            let place = |locator: &Locator<'_>, path, side| {
                locator.place(path, side).to_string()
            };
            let (near, far) = (&path, &deeper);
            assert_eq!(place(&at, far, Side::Key), place(&at, near, Side::Key));
            assert_eq!(place(&bare, far, Side::Value), "c.yml:1:1");
        }
        Ok(())
    }
}

/// How many cases the placing property runs.
static PLACES: Budget = Budget::of(Cases::PLENTY);

#[test]
fn a_path_the_file_lacks_is_placed_at_the_nearest_path_it_has() {
    check!().with_type::<Placing>().for_each(|placing| {
        if !PLACES.spend() {
            return Ok(());
        }
        placing.agrees()
    });
}
