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

#[test]
fn a_settled_choice_never_asks_the_terminal_and_a_fixed_one_stays() {
    check!()
        .with_type::<(NoColor, Host)>()
        .exhaustive()
        .for_each(|(no_color, host)| {
            let choice = Ansi::of(*no_color, *host);
            let settled = choice.settled();
            assert_ne!(settled, Ansi::IfTerminal);
            if choice != Ansi::IfTerminal {
                assert_eq!(settled, choice);
            }
            let plain = format!("{:?}", Ansi::Never.theme());
            let coloured = format!("{:?}", settled.theme()) != plain;
            assert_eq!(coloured, settled == Ansi::Always);
        });
}
