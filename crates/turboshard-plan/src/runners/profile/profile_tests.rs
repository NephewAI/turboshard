//! Property tests for the shard profile.

use bolero::check;

use super::*;

#[test]
fn a_profile_serializes_back_and_sizes_its_workers_and_ram() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let json = serde_json::to_string(profile).unwrap_or_default();
        assert_eq!(serde_json::from_str(&json).ok(), Some(*profile));
        let TaskWorkers(workers) = profile.task_workers();
        let cpus = u16::from(profile.cpus);
        assert!(workers >= 1);
        assert!(workers <= cpus.max(1));
        let each = cpus.checked_div(u16::from(u8::from(profile.concurrency)));
        assert_eq!(Some(workers), each.map(|each| each.max(1)));
        let RunnerRam(ram) = profile.runner_ram();
        let want = u32::from(cpus)
            .saturating_mul(u32::from(u16::from(profile.ram_per_cpu)));
        assert_eq!(ram, want);
    });
}

#[test]
fn a_profile_loads_exactly_when_its_numbers_are_above_zero() {
    check!()
        .with_type::<(u16, u8)>()
        .for_each(|(cpus, concurrency)| {
            let json =
                format!("{{\"cpus\":{cpus},\"concurrency\":{concurrency}}}");
            let loaded = serde_json::from_str::<ShardProfile>(&json);
            assert_eq!(loaded.is_ok(), *cpus > 0 && *concurrency > 0);
            let unknown = serde_json::from_str::<ShardProfile>(r#"{"cpu":2}"#);
            assert!(unknown.is_err());
        });
}
