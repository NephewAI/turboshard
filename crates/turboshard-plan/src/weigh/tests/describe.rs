//! Properties of the words a weight is described in.

use bolero::check;

use super::*;

#[test]
fn a_weight_describes_its_milliseconds_and_where_they_came_from() {
    check!()
        .with_type::<(WeightSource, u32)>()
        .for_each(|(source, millis)| {
            let weight = TaskWeight {
                duration: DurationMillis(u64::from(*millis)),
                source: source.clone(),
            };
            let words = weight.describe_weight();
            assert!(words.starts_with(&format!("{millis} ms, from ")));
            let named = match source {
                WeightSource::Cache { hash, run } => {
                    format!("{hash} in run {}", run.0)
                }
                WeightSource::NameMean { task } => task.to_string(),
                WeightSource::Fallback { rule } => rule.0.to_string(),
                WeightSource::Default => "default-seconds".to_owned(),
            };
            assert!(words.ends_with(&named), "{words}");
        });
}
