//! Properties of heredoc delimiters.

use bolero::check;

use super::{Delimiter, Seed};

#[test]
fn a_delimiter_is_never_found_in_the_value_it_guards() {
    check!()
        .with_type::<(String, Seed)>()
        .for_each(|(value, seed)| {
            let delimiter = Delimiter::avoiding(value, *seed).to_string();
            assert!(!value.contains(&delimiter));
        });
}
