//! A `runs-on` as one line.

use std::fmt::{self, Display};

use turboshard_plan::{Label, RenderedRunsOn};

/// A `runs-on` as one line.
pub(super) struct Runner<'a>(pub(super) &'a RenderedRunsOn);

/// Labels, comma-separated.
fn joined(labels: &[Label]) -> String {
    let labels: Vec<String> = labels.iter().map(ToString::to_string).collect();
    labels.join(", ")
}

impl Display for Runner<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            RenderedRunsOn::Label(label) => label.fmt(f),
            RenderedRunsOn::Labels(list) => f.write_str(&joined(list)),
            RenderedRunsOn::Group {
                group,
                labels: list,
            } => write!(f, "{group}: {}", joined(list)),
        }
    }
}

#[cfg(test)]
mod tests;
