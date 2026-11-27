//! Properties of the colour choice.

use bolero::check;

use super::Ansi;
use crate::environment::{Host, NoColor};

#[test]
fn colour_follows_no_color_then_the_host_then_the_terminal() {
    check!()
        .with_type::<(NoColor, Host)>()
        .exhaustive()
        .for_each(|(no_color, host)| {
            let expected = match (no_color, host) {
                (NoColor::Requested, _) => Ansi::Never,
                (NoColor::Unset, Host::Github) => Ansi::Always,
                (NoColor::Unset, Host::Local) => Ansi::IfTerminal,
            };
            assert_eq!(Ansi::of(*no_color, *host), expected);
        });
}
