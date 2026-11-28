//! Properties of the shard profile.

use bolero::check;

use super::*;

#[test]
fn a_profile_serializes_back_to_itself() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let json = serde_json::to_string(profile).unwrap_or_default();
        assert_eq!(serde_json::from_str(&json).ok(), Some(*profile));
    });
}

#[test]
fn every_number_above_zero_loads_and_zero_never_does() {
    check!()
        .with_type::<(u16, u8)>()
        .for_each(|(cpus, concurrency)| {
            let json =
                format!(r#"{{"cpus":{cpus},"concurrency":{concurrency}}}"#);
            let loaded = serde_json::from_str::<ShardProfile>(&json);
            assert_eq!(loaded.is_ok(), *cpus > 0 && *concurrency > 0);
        });
}

#[test]
fn workers_are_cpus_over_concurrency_and_at_least_one() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let TaskWorkers(workers) = profile.task_workers();
        let cpus = profile.cpus.as_number().get();
        assert!(workers >= 1);
        assert!(workers <= cpus.max(1));
        let each =
            cpus.checked_div(u16::from(profile.concurrency.as_number().get()));
        assert_eq!(Some(workers), each.map(|each| each.max(1)));
    });
}

#[test]
fn ram_is_cpus_times_ram_per_cpu() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let RunnerRam(ram) = profile.runner_ram();
        let want = u32::from(profile.cpus.as_number().get())
            .saturating_mul(u32::from(profile.ram_per_cpu.as_number().get()));
        assert_eq!(ram, want);
    });
}

#[test]
fn an_unknown_key_or_a_bad_speed_fails() {
    check!().with_type::<(u8, f64)>().for_each(|(_, speed)| {
        let json = format!(r#"{{"speed":{speed}}}"#);
        let loaded = serde_json::from_str::<ShardProfile>(&json);
        assert_eq!(loaded.is_ok(), speed.is_finite() && *speed > 0.0);
        let unknown = serde_json::from_str::<ShardProfile>(r#"{"cpu":2}"#);
        assert!(unknown.is_err());
    });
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
