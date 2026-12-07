//! Reading a weight source the way the properties need.

use crate::tasks::weight::WeightSource;

impl WeightSource {
    /// The part of the source an explanation must name.
    pub(in super::super) fn describe_origin(&self) -> String {
        match self {
            Self::Cache { hash, .. } => hash.to_string(),
            Self::NameMean { task } => task.to_string(),
            Self::Fallback { rule } => rule.0.to_string(),
            Self::Default => "default-seconds".to_owned(),
        }
    }
}
