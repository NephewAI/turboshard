//! Properties of the non-empty wrapper's schema.

use bolero::{TypeGenerator, check};
use indexmap::IndexMap;
use schemars::JsonSchema;
use turboshard_plan::PoolName;

use super::NonEmpty;

/// A collection kind that can be non-empty.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum CollectionKind {
    List,
    Map,
}

#[test]
fn a_non_empty_schema_is_named_for_its_collection() {
    check!()
        .with_type::<CollectionKind>()
        .exhaustive()
        .for_each(|kind| match kind {
            CollectionKind::List => assert_eq!(
                NonEmpty::<Vec<String>>::schema_name(),
                Vec::<String>::schema_name()
            ),
            CollectionKind::Map => assert_eq!(
                NonEmpty::<IndexMap<PoolName, u8>>::schema_name(),
                IndexMap::<PoolName, u8>::schema_name()
            ),
        });
}
