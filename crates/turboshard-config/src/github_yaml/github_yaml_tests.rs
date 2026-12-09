//! The properties of the dialect: what it reads as a value and what it
//! refuses.

use bolero::{check, one_value_of};

use crate::GithubYaml;

#[test]
fn a_bool_is_written_true_or_false_in_any_core_case_and_nothing_else() {
    let samples = one_value_of([
        ("true", Some(true)),
        ("False", Some(false)),
        ("TRUE", Some(true)),
        ("yes", None),
        ("No", None),
        ("on", None),
        ("'true'", None),
    ]);
    check!()
        .with_generator(samples)
        .exhaustive()
        .for_each(|(text, flag)| {
            let read = serde_saphyr::from_str_with_options::<bool>(
                text,
                GithubYaml::build_options(),
            );
            assert_eq!(read.ok(), *flag, "{text}");
        });
}

#[test]
fn an_integer_is_decimal_or_lowercase_prefixed_without_underscores() {
    let samples = one_value_of([
        ("10", Some(10)),
        ("0x10", Some(16)),
        ("0o10", Some(8)),
        ("1_000", None),
        ("0X10", None),
    ]);
    check!()
        .with_generator(samples)
        .exhaustive()
        .for_each(|(text, number)| {
            let read = serde_saphyr::from_str_with_options::<u32>(
                text,
                GithubYaml::build_options(),
            );
            assert_eq!(read.ok(), *number, "{text}");
        });
}
