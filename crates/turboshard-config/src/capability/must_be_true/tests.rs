//! The property that a required-true flag reads only `true` and always writes
//! `true`.

use bolero::check;

use super::MustBeTrue;

#[test]
fn a_flag_reads_exactly_when_it_is_true_and_writes_true() {
    check!().with_type::<bool>().exhaustive().for_each(|flag| {
        let read = serde_json::from_value::<MustBeTrue>((*flag).into());
        assert_eq!(read.is_ok(), *flag);
        let written = serde_json::to_value(MustBeTrue).unwrap_or_default();
        assert_eq!(written, serde_json::Value::Bool(true));
    });
}
