//! The property that a pool with no `group` key belongs to the `default` job
//! group.

use bolero::check;
use turboshard_plan::{JobGroup, PoolName};

use super::PoolConfig;
use crate::lib_tests::helpers::config_cases::CaseError;

#[test]
fn a_pool_without_a_group_is_in_the_default_group() {
    check!().with_type::<PoolConfig>().for_each(|pool| {
        let mut value = serde_json::to_value(pool)?;
        value
            .as_object_mut()
            .ok_or(CaseError::Missing)?
            .remove("group");
        let read: PoolConfig = serde_json::from_value(value)?;
        assert_eq!(read.group, JobGroup::from("default"));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_pools_shared_speed_reaches_the_planners_pool() {
    check!().with_type::<PoolConfig>().for_each(|pool| {
        let built = pool.build_runner_pool(&PoolName::from("any"));
        assert_eq!(built.shard.shared_speed, pool.shard.shared_speed);
        let json = serde_json::to_value(pool)?;
        let speed = json.pointer("/shard/shared-speed");
        assert_eq!(
            speed.and_then(serde_json::Value::as_u64),
            Some(u64::from(u8::from(pool.shard.shared_speed)))
        );
        Ok::<(), CaseError>(())
    });
}
