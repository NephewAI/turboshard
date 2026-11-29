//! The answer for every hash asked.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use turboshard_plan::TaskHash;

use super::CacheLookup;

/// The answer for every hash asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct HashAnswers(pub BTreeMap<TaskHash, CacheLookup>);
