//! Properties of the colour choice.

use bolero::check;

use super::{Ansi, Terminal};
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
        .with_type::<(NoColor, Host, Terminal)>()
        .exhaustive()
        .for_each(|(no_color, host, terminal)| {
            let choice = Ansi::of(*no_color, *host);
            let settled = choice.settled(*terminal);
            assert_ne!(settled, Ansi::IfTerminal);
            if choice != Ansi::IfTerminal {
                assert_eq!(settled, choice);
            }
            let plain = format!("{:?}", Ansi::Never.theme());
            let coloured = format!("{:?}", settled.theme()) != plain;
            assert_eq!(coloured, settled == Ansi::Always);
        });
}

#[test]
fn a_terminal_check_settles_on_what_the_terminal_is() {
    check!()
        .with_type::<Terminal>()
        .exhaustive()
        .for_each(|terminal| {
            let expected = match terminal {
                Terminal::Attached => Ansi::Always,
                Terminal::Detached => Ansi::Never,
            };
            assert_eq!(Ansi::IfTerminal.settled(*terminal), expected);
        });
}

#[test]
fn a_terminal_check_maps_to_attached_or_detached() {
    check!()
        .with_type::<bool>()
        .exhaustive()
        .for_each(|is_terminal| {
            let terminal = Terminal::from(*is_terminal);
            assert_eq!(terminal == Terminal::Attached, *is_terminal);
        });
}
