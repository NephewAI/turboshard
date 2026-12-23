//! Property tests for the shard profile.

use std::time::Duration;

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
        let RunnerRam(shared) = profile.shared_ram();
        assert_eq!(shared, want.saturating_sub(1).max(1));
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

#[test]
fn a_shared_speed_loads_exactly_from_1_to_100_percent() {
    check!().with_type::<i32>().for_each(|percent| {
        let json = format!("{{\"shared-speed\":{percent}}}");
        let loaded = serde_json::from_str::<ShardProfile>(&json);
        assert_eq!(loaded.is_ok(), (1..=100).contains(percent));
    });
}

#[test]
fn a_profile_without_a_shared_speed_keeps_seventy_percent() {
    check!().with_type::<u16>().for_each(|cpus| {
        let json = format!("{{\"cpus\":{}}}", cpus.saturating_add(1));
        let loaded = serde_json::from_str::<ShardProfile>(&json).unwrap();
        assert_eq!(u8::from(loaded.shared_speed), 70);
    });
}

#[test]
fn a_runner_does_the_work_of_its_tasks_at_the_speed_they_share() {
    check!().with_type::<ShardProfile>().for_each(|profile| {
        let lanes = u16::from(u8::from(profile.concurrency));
        let speed = u16::from(u8::from(profile.shared_speed));
        let want = if lanes == 1 {
            100
        } else {
            lanes.saturating_mul(speed)
        };
        assert_eq!(profile.measure_throughput(), want);
    });
}

#[test]
fn a_time_factor_loads_exactly_from_a_tenth_to_ten() {
    check!().with_type::<f64>().for_each(|factor| {
        let json = format!("{{\"time-factor\":{}}}", serde_json::json!(factor));
        let loaded = serde_json::from_str::<ShardProfile>(&json);
        assert_eq!(loaded.is_ok(), (0.1..=10.0).contains(factor));
        let bare =
            serde_json::from_value::<TimeFactor>(serde_json::json!(factor));
        assert_eq!(bare.is_ok(), (0.1..=10.0).contains(factor));
    });
}

#[test]
fn a_profile_without_a_time_factor_keeps_one_and_the_factor_round_trips() {
    check!()
        .with_type::<(u16, TimeFactor)>()
        .for_each(|(cpus, factor)| {
            let json = format!("{{\"cpus\":{}}}", cpus.saturating_add(1));
            let loaded = serde_json::from_str::<ShardProfile>(&json).unwrap();
            assert_eq!(loaded.time_factor, TimeFactor::default());
            let text = serde_json::to_string(factor).unwrap();
            assert_eq!(
                serde_json::from_str::<TimeFactor>(&text).unwrap(),
                *factor
            );
        });
}

#[test]
fn scaling_by_a_factor_then_normalizing_gives_the_time_back() {
    check!()
        .with_type::<(u32, TimeFactor)>()
        .for_each(|(millis, factor)| {
            let time = Duration::from_millis(u64::from(*millis));
            let back = factor.normalize_duration(factor.scale_duration(time));
            assert!(back.abs_diff(time) <= Duration::from_micros(1));
            let neutral = TimeFactor::default();
            assert_eq!(neutral.scale_duration(time), time);
            assert_eq!(neutral.normalize_duration(time), time);
        });
}
