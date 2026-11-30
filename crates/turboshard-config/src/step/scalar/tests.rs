//! A number or boolean reads as the text it is written as.

use bolero::check;
use serde::Deserialize;
use serde::de::value::{
    BoolDeserializer, Error, F64Deserializer, I64Deserializer, U64Deserializer,
};

use super::ScalarText;

#[test]
fn a_number_or_boolean_reads_as_the_text_it_is_written_as() {
    check!().with_type::<(bool, i64, u64, f64)>().for_each(
        |(flag, signed, count, float)| {
            let read = [
                ScalarText::deserialize(BoolDeserializer::<Error>::new(*flag))
                    .ok()
                    .map(|scalar| scalar.0),
                ScalarText::deserialize(I64Deserializer::<Error>::new(*signed))
                    .ok()
                    .map(|scalar| scalar.0),
                ScalarText::deserialize(U64Deserializer::<Error>::new(*count))
                    .ok()
                    .map(|scalar| scalar.0),
                ScalarText::deserialize(F64Deserializer::<Error>::new(*float))
                    .ok()
                    .map(|scalar| scalar.0),
            ];
            let want = [
                flag.to_string(),
                signed.to_string(),
                count.to_string(),
                float.to_string(),
            ];
            assert_eq!(read, want.map(Some));
        },
    );
}
