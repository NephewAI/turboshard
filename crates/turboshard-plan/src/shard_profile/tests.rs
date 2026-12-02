//! Properties of the shard profile.

use bolero::check;

use super::*;

#[test]
fn a_profile_serializes_back_and_sizes_its_workers_and_ram() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let json = serde_json::to_string(profile).unwrap_or_default();
        assert_eq!(serde_json::from_str(&json).ok(), Some(*profile));
        let TaskWorkers(workers) = profile.task_workers();
        let cpus = profile.cpus.as_number().get();
        assert!(workers >= 1);
        assert!(workers <= cpus.max(1));
        let each =
            cpus.checked_div(u16::from(profile.concurrency.as_number().get()));
        assert_eq!(Some(workers), each.map(|each| each.max(1)));
        let RunnerRam(ram) = profile.runner_ram();
        let want = u32::from(cpus)
            .saturating_mul(u32::from(profile.ram_per_cpu.as_number().get()));
        assert_eq!(ram, want);
    });
}

#[test]
fn a_profile_loads_exactly_when_its_numbers_are_above_zero() {
    check!().with_type::<(u16, u8, f64)>().for_each(
        |(cpus, concurrency, speed)| {
            let json = format!(
                "{{\"cpus\":{cpus},\"concurrency\":{concurrency},\
                 \"speed\":{speed}}}"
            );
            let loaded = serde_json::from_str::<ShardProfile>(&json);
            let valid = *cpus > 0
                && *concurrency > 0
                && speed.is_finite()
                && *speed > 0.0;
            assert_eq!(loaded.is_ok(), valid);
            let unknown = serde_json::from_str::<ShardProfile>(r#"{"cpu":2}"#);
            assert!(unknown.is_err());
        },
    );
}

#[test]
fn a_speed_is_above_zero_and_finite() {
    check!().with_type::<i8>().exhaustive().for_each(|tenths| {
        let value = f64::from(*tenths) / 10.0;
        assert_eq!(RunnerSpeed::try_from(value).is_ok(), *tenths > 0);
    });
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    assert!(
        bad.into_iter()
            .all(|bad| RunnerSpeed::try_from(bad).is_err())
    );
}
