use std::collections::BTreeSet;

use bolero::check;
use serde::Deserialize;

use super::NoStrays;

/// An object with one known key, plus whatever other keys the flattened guard
/// refuses.
#[derive(Debug, Deserialize)]
struct Known {
    /// The one key that the object accepts.
    #[serde(rename = "known")]
    _known: u8,
    /// The flattened guard, which refuses every other key.
    #[serde(flatten)]
    _strays: NoStrays,
}

#[test]
fn an_object_loads_exactly_when_it_has_no_key_but_the_known_one() {
    check!().with_type::<BTreeSet<String>>().for_each(|extra| {
        let mut object: serde_json::Map<String, serde_json::Value> =
            extra.iter().map(|key| (key.clone(), 1.into())).collect();
        object.insert("known".to_owned(), 1.into());
        let loaded = serde_json::from_value::<Known>(object.into());
        let strays = extra.iter().filter(|key| *key != "known").count();
        assert_eq!(loaded.is_ok(), strays == 0);
        if let Err(error) = loaded {
            assert!(error.to_string().starts_with("unknown field `"));
        }
        let flat = serde_json::from_value::<NoStrays>(extra.len().into());
        assert!(flat.is_err_and(|error| {
            error.to_string().contains("no other keys")
        }));
    });
}
