//! Values that are lists or objects.

use bolero::check;

use crate::actions::setups::expr::Value;
use crate::actions::setups::expr::value::Member;

#[test]
fn a_list_or_an_object_has_no_number_and_is_always_true() {
    check!().with_type::<Vec<f64>>().for_each(|numbers| {
        let items = numbers.iter().map(|n| Value::Number(*n)).collect();
        let list = Value::array(items);
        let object = Value::object([("key", list.clone())]);
        for value in [list, object] {
            assert!(value.number().is_nan());
            assert!(value.truthy());
        }
    });
}

#[test]
fn setting_a_member_replaces_it_whatever_its_case_or_adds_it() {
    check!()
        .with_type::<(Vec<(String, String)>, String, String)>()
        .for_each(|(pairs, key, text)| {
            let key = &format!("key{key}");
            let loud = (key.to_ascii_uppercase(), Value::text("before"));
            let pairs = pairs.iter().map(|(k, v)| (k.clone(), Value::text(v)));
            let object = Value::object(pairs.chain([loud]));
            let members_of = |value: &Value| match value {
                Value::Object(members) => members.as_ref().clone(),
                _ => Vec::new(),
            };
            let base = members_of(&object);
            let set = object.with(key, Value::text(text));
            let members = members_of(&set);
            let named = |m: &&Member| m.key.eq_ignore_ascii_case(key);
            let first = members.iter().find(named).map(|m| &m.value);
            assert_eq!(first, Some(&Value::text(text)));
            let had = base.iter().any(|m| m.key.eq_ignore_ascii_case(key));
            assert_eq!(
                members.len(),
                base.len().saturating_add(usize::from(!had))
            );
            let alone = Value::Null.with(key, Value::text(text));
            let one = Value::object([(key.clone(), Value::text(text))]);
            assert_eq!(alone, one);
        });
}
