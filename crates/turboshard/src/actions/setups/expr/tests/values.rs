//! Values that are lists or objects.

use bolero::check;

use crate::actions::setups::expr::Value;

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
