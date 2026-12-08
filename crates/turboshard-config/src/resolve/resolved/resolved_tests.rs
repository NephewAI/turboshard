//! The property that a config without a `default` profile gets one that holds
//! every pool.

use bolero::check;
use turboshard_plan::{PoolName, ProfileName};

use crate::RawConfig;
use crate::lib_tests::helpers::config_cases::CaseError;

#[test]
fn without_a_default_profile_it_holds_every_pool() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.profiles.remove(&ProfileName::from("default"));
        let every: Vec<PoolName> = raw.pools.keys().cloned().collect();
        let Some(loaded) = raw.load_case()? else {
            return Ok(());
        };
        let default = loaded.config.profiles.get(&ProfileName::from("default"));
        assert_eq!(default.map(|names| &**names), Some(&every));
        Ok::<(), CaseError>(())
    });
}
