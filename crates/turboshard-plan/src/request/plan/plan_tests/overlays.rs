//! Property tests for the overlays a shard applies.

use bolero::check;
use bolero::generator::TypeGenerator;

use super::*;

/// The way that an overlay's `when` is written.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum WhenText {
    Absent,
    Empty,
    Blank,
    False,
    PaddedFalse,
    True,
    Word,
}

impl WhenText {
    /// Returns the template text, or `None` when the overlay has no `when`.
    fn as_text(self) -> Option<&'static str> {
        match self {
            Self::Absent => None,
            Self::Empty => Some(""),
            Self::Blank => Some("  "),
            Self::False => Some("false"),
            Self::PaddedFalse => Some(" false "),
            Self::True => Some("true"),
            Self::Word => Some("yes"),
        }
    }

    /// Returns whether an overlay with this `when` applies.
    fn is_applying(self) -> bool {
        matches!(self, Self::Absent | Self::True | Self::Word)
    }
}

#[test]
fn an_overlay_applies_exactly_when_its_when_renders_truthy() {
    check!()
        .with_type::<(PlanRequest, OverlayName, WhenText)>()
        .for_each(|(request, name, when)| {
            let overlay = EnvOverlay {
                when: when.as_text().and_then(|text| text.parse().ok()),
                ..EnvOverlay::setting_z(Vec::new())
            };
            let request = request
                .clone()
                .into_repaired()
                .tagged_env(name)
                .with_overlay(name, overlay);
            let Some((_, plan)) = request.solve_repaired() else {
                return;
            };
            let tasks = plan.shards.iter().flat_map(|s| &s.entry.tasks);
            tasks.for_each(|task| {
                assert_eq!(
                    task.env.contains_key(&EnvVar::from("Z")),
                    when.is_applying()
                );
            });
        });
}
