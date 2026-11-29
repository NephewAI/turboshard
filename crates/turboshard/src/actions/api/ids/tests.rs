//! Properties of the names and addresses the API takes.

use bolero::{TypeGenerator, check};

use super::ApiUrl;
use crate::actions::api::segment::Segment;
use turboshard_setups::RepoSlug;

/// A piece of a name, most of them a path's or URL's trouble.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Piece {
    /// A letter.
    Letter,
    /// A dot.
    Dot,
    /// A slash.
    Slash,
    /// A percent sign.
    Percent,
    /// A dash.
    Dash,
    /// A backslash.
    Backslash,
}

impl Piece {
    /// The text of pieces.
    fn spelled(pieces: &[Self]) -> String {
        let spell = |piece: &Self| match piece {
            Self::Letter => 'a',
            Self::Dot => '.',
            Self::Slash => '/',
            Self::Percent => '%',
            Self::Dash => '-',
            Self::Backslash => '\\',
        };
        pieces.iter().map(spell).collect()
    }
}

#[test]
fn a_repository_that_parses_names_no_path_segment_that_climbs() {
    check!().with_type::<(Vec<Piece>, Vec<Piece>)>().for_each(
        |(owner, name)| {
            let text =
                format!("{}/{}", Piece::spelled(owner), Piece::spelled(name));
            if let Ok(slug) = text.parse::<RepoSlug>() {
                let owner = Segment(&slug.owner.to_string()).to_string();
                let name = Segment(&slug.name.to_string()).to_string();
                let path = format!("/repos/{owner}/{name}/zipball");
                assert!(
                    path.split('/').all(|part| part != "." && part != "..")
                );
            }
        },
    );
}

#[test]
fn a_segment_is_never_a_dot_or_two_whatever_it_holds() {
    check!().with_type::<Vec<Piece>>().for_each(|pieces| {
        let shown = Segment(&Piece::spelled(pieces)).to_string();
        assert!(!shown.contains('/') && shown != "." && shown != "..");
    });
}

/// How an address starts.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Scheme {
    /// `https`.
    Https,
    /// `http`.
    Http,
    /// `ftp`.
    Ftp,
}

/// Where an address points.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Host {
    /// A public name.
    Public,
    /// `localhost`.
    Localhost,
    /// An IPv4 loopback.
    LoopbackV4,
    /// The IPv6 loopback.
    LoopbackV6,
    /// A private address, which is not loopback.
    Private,
}

#[test]
fn an_api_address_is_https_or_http_to_this_machine_only() {
    check!()
        .with_type::<(Scheme, Host)>()
        .exhaustive()
        .for_each(|(scheme, host)| {
            assert!("mailto:a@b".parse::<ApiUrl>().is_err());
            let scheme = match scheme {
                Scheme::Https => "https",
                Scheme::Http => "http",
                Scheme::Ftp => "ftp",
            };
            let (host, loopback) = match host {
                Host::Public => ("api.github.com", false),
                Host::Localhost => ("localhost", true),
                Host::LoopbackV4 => ("127.0.0.1", true),
                Host::LoopbackV6 => ("[::1]", true),
                Host::Private => ("10.0.0.1", false),
            };
            let read = format!("{scheme}://{host}:8080/api").parse::<ApiUrl>();
            assert_eq!(
                read.is_ok(),
                scheme == "https" || (scheme == "http" && loopback)
            );
        });
}
