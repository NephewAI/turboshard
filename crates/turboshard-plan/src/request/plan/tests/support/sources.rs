//! A helper that reads the text a weight source must give in an explanation.

use crate::tasks::weight::WeightSource;

impl WeightSource {
    /// Returns the part of the source that an explanation must name.
    pub(in super::super) fn describe_origin(&self) -> String {
        match self {
            Self::Cache { hash, .. } => hash.to_string(),
            Self::NameMean { task } => task.to_string(),
            Self::Fallback { rule } => rule.0.to_string(),
            Self::Default => "default-seconds".to_owned(),
        }
    }
}
