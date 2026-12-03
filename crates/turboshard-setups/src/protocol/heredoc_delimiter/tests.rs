//! Properties of heredoc delimiters.

use bolero::check;

use super::{DelimiterSeed, HeredocDelimiter};

#[test]
fn a_delimiter_is_never_found_in_the_value_it_guards() {
    check!().with_type::<(String, DelimiterSeed)>().for_each(
        |(value, seed)| {
            let delimiter =
                HeredocDelimiter::choose_avoiding(value, *seed).to_string();
            assert!(!value.contains(&delimiter));
        },
    );
}
