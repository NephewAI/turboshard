//! This module holds the properties of the Node versions that an action may
//! name.

use bolero::check;

use super::NodeRuntime;

#[test]
fn only_node20_and_node24_parse_and_a_refusal_names_the_version() {
    check!()
        .with_generator(0..=u8::MAX)
        .exhaustive()
        .for_each(|version| {
            let named = format!("node{version}");
            let parsed = named.parse::<NodeRuntime>();
            assert_eq!(parsed.is_ok(), matches!(version, 20 | 24));
            if let Err(error) = parsed {
                assert_eq!(error.using.as_str(), named);
                assert!(error.to_string().contains(&named));
            }
        });
}
