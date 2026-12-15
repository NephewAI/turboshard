//! Property tests for the failure rates and the threshold.

use bolero::check;

use super::*;

#[test]
fn a_probability_is_accepted_exactly_inside_zero_and_one() {
    check!().with_type::<f64>().for_each(|raw| {
        let edges = [*raw, raw.abs().fract(), 0.0, 1.0, -0.0, f64::NAN];
        for each in edges {
            let made = FailureProbability::try_from(each);
            assert_eq!(made.is_ok(), each > 0.0 && each < 1.0);
        }
    });
}

#[test]
fn a_rate_key_reads_back_as_the_id_or_the_name_it_was_written_from() {
    check!().with_type::<RateKey>().for_each(|key| {
        let again: RateKey = key.to_string().parse().unwrap();
        assert_eq!(&again, key);
    });
}

#[test]
fn a_task_takes_the_id_rate_then_the_name_rate_then_the_default() {
    check!()
        .with_type::<(
            FailureRates,
            TaskKey,
            Option<FailureProbability>,
            Option<FailureProbability>,
        )>()
        .for_each(|(rates, id, by_id, by_name)| {
            let mut rates = rates.clone();
            rates.tasks.remove(&RateKey::Id(id.clone()));
            rates.tasks.remove(&RateKey::Task(id.task.clone()));
            let expected = by_id.or(*by_name).unwrap_or(rates.default);
            if let Some(chance) = by_name {
                rates.tasks.insert(RateKey::Task(id.task.clone()), *chance);
            }
            if let Some(chance) = by_id {
                rates.tasks.insert(RateKey::Id(id.clone()), *chance);
            }
            assert_eq!(rates.find_probability(id), expected);
        });
}

#[test]
fn rates_load_from_a_flat_map_with_a_default_key_and_reject_bad_chances() {
    check!()
        .with_type::<(FailureRates, f64)>()
        .for_each(|(rates, raw)| {
            let text = serde_json::to_string(rates).unwrap();
            assert_eq!(
                &serde_json::from_str::<FailureRates>(&text).unwrap(),
                rates
            );
            let mut written = serde_json::to_value(rates).unwrap();
            written["bad"] = serde_json::json!(raw);
            let loaded = serde_json::from_value::<FailureRates>(written);
            assert_eq!(loaded.is_ok(), *raw > 0.0 && *raw < 1.0);
        });
}

#[test]
fn promotion_is_exactly_a_cost_per_failure_under_the_threshold() {
    check!()
        .with_type::<(FailureRates, TaskKey, Duration, FailureThreshold)>()
        .for_each(|(rates, id, duration, threshold)| {
            let chance = rates.find_probability(id);
            let under =
                duration.as_secs_f64() / chance.0 < threshold.0.as_secs_f64();
            let promoted = rates.decide_promotion(id, *duration, *threshold);

            assert_eq!(promoted, TaskPromotion::from(under));
        });
}
