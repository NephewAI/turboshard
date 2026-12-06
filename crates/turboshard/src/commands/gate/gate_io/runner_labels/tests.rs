//! Properties of a `runs-on` as one line.

use bolero::check;
use turboshard_plan::{Label, Rendered, RenderedRunsOn};

use super::RunnerLabels;

#[test]
fn a_runner_reads_as_its_label_its_labels_or_its_group_and_labels() {
    let cases = (bolero_generator::produce::<(Label, Vec<Label>)>(), 0..3_u8);
    check!()
        .with_generator(cases)
        .for_each(|((one, many), kind)| {
            let list: Vec<String> =
                many.iter().map(ToString::to_string).collect();
            let (runs_on, wanted) = match kind {
                0 => (
                    RenderedRunsOn::Label(Rendered::from(one.to_string())),
                    one.to_string(),
                ),
                1 => (RenderedRunsOn::Labels(many.clone()), list.join(", ")),
                _ => (
                    RenderedRunsOn::Group {
                        group: one.clone(),
                        labels: many.clone(),
                    },
                    format!("{one}: {}", list.join(", ")),
                ),
            };
            assert_eq!(RunnerLabels(&runs_on).to_string(), wanted);
        });
}
