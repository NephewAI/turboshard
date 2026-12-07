//! Datalog rules for task weights: a recorded duration, a name mean, a fallback
//! rule or the default.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that give each task a weight and record where the weight
/// came from.
    weights:
    relation task_name(usize, TaskName);
    relation recorded_duration(usize, RecordedDuration);
    relation rule_match(usize, RuleIndex);
    relation fallback_rule(RuleIndex, Duration);
    relation default_weight(Duration);

    relation recorded_ms(TaskName, usize, Duration);
    relation recorded_name(TaskName);
    relation name_mean(TaskName, Duration);
    relation first_match(usize, RuleIndex);
    relation has_record(usize);
    relation has_mean(usize);
    relation has_rule(usize);

    recorded_ms(name, task, record.duration) <--
        recorded_duration(task, record), task_name(task, name);
    recorded_name(name) <-- recorded_ms(name, _, _);
    name_mean(name, average_over(total, taken)) <--
        recorded_name(name),
        agg total = sum_durations(ms) in recorded_ms(name, _, ms),
        agg taken = count() in recorded_ms(name, _, _);
    first_match(task, rule) <--
        task_name(task, _), agg rule = min(each) in rule_match(task, each);
    has_record(task) <-- recorded_duration(task, _);
    has_mean(task) <-- task_name(task, name), name_mean(name, _);
    has_rule(task) <-- rule_match(task, _);

    task_weight(task, record.duration, WeightSource::Cache {
        hash: record.hash.clone(),
        run: record.run,
    }) <-- recorded_duration(task, record);
    task_weight(task, average,
    WeightSource::NameMean { task: name.clone() }) <--
        task_name(task, name), !has_record(task), name_mean(name, average);
    task_weight(task, ms, WeightSource::Fallback { rule: *rule }) <--
        first_match(task, rule), fallback_rule(rule, ms), !has_mean(task);
    task_weight(task, ms, WeightSource::Default) <--
        task_name(task, _), default_weight(ms),
        !has_mean(task), !has_rule(task);
}
