//! Weights: a recorded duration, the name's mean, a fallback, the default.

use ascent::ascent_source;

ascent_source! {
    /// The weight rules.
    weights:
    relation named(usize, TaskName);
    relation recorded(usize, RecordedDuration);
    relation matches(usize, RuleIndex);
    relation fallback(RuleIndex, DurationMillis);
    relation default_weight(DurationMillis);

    relation recorded_ms(TaskName, usize, DurationMillis);
    relation recorded_name(TaskName);
    relation mean(TaskName, DurationMillis);
    relation first_match(usize, RuleIndex);
    relation has_record(usize);
    relation has_mean(usize);
    relation has_rule(usize);

    recorded_ms(name, task, record.duration) <--
        recorded(task, record), named(task, name);
    recorded_name(name) <-- recorded_ms(name, _, _);
    mean(name, total.mean_over(taken)) <--
        recorded_name(name),
        agg total = sum(ms) in recorded_ms(name, _, ms),
        agg taken = count() in recorded_ms(name, _, _);
    first_match(task, rule) <--
        named(task, _), agg rule = min(each) in matches(task, each);
    has_record(task) <-- recorded(task, _);
    has_mean(task) <-- named(task, name), mean(name, _);
    has_rule(task) <-- matches(task, _);

    weight(task, record.duration, WeightSource::Cache {
        hash: record.hash.clone(),
        run: record.run,
    }) <-- recorded(task, record);
    weight(task, average, WeightSource::NameMean { task: name.clone() }) <--
        named(task, name), !has_record(task), mean(name, average);
    weight(task, ms, WeightSource::Fallback { rule: *rule }) <--
        first_match(task, rule), fallback(rule, ms), !has_mean(task);
    weight(task, ms, WeightSource::Default) <--
        named(task, _), default_weight(ms),
        !has_mean(task), !has_rule(task);
}
