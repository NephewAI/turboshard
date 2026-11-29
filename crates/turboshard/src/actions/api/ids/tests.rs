//! Properties of the names and addresses the API takes.

use bolero::{TypeGenerator, check};

use super::ApiUrl;
use crate::actions::api::segment::PathSegment;
use turboshard_setups::RepoSlug;

/// A piece of a name, most of them a path's or URL's trouble.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum IdPiece {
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

impl IdPiece {
    /// The text of pieces.
    fn spell_pieces(pieces: &[Self]) -> String {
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
    check!()
        .with_type::<(Vec<IdPiece>, Vec<IdPiece>)>()
        .for_each(|(owner, name)| {
            let text = format!(
                "{}/{}",
                IdPiece::spell_pieces(owner),
                IdPiece::spell_pieces(name)
            );
            if let Ok(slug) = text.parse::<RepoSlug>() {
                let owner = PathSegment(&slug.owner.to_string()).to_string();
                let name = PathSegment(&slug.name.to_string()).to_string();
                let path = format!("/repos/{owner}/{name}/zipball");
                assert!(
                    path.split('/').all(|part| part != "." && part != "..")
                );
            }
        });
}

#[test]
fn a_segment_is_never_a_dot_or_two_whatever_it_holds() {
    check!().with_type::<Vec<IdPiece>>().for_each(|pieces| {
        let shown = PathSegment(&IdPiece::spell_pieces(pieces)).to_string();
        assert!(!shown.contains('/') && shown != "." && shown != "..");
    });
}

/// How an address starts.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum UrlScheme {
    /// `https`.
    Https,
    /// `http`.
    Http,
    /// `ftp`.
    Ftp,
}

/// Where an address points.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum UrlHost {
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
        .with_type::<(UrlScheme, UrlHost)>()
        .exhaustive()
        .for_each(|(scheme, host)| {
            assert!("mailto:a@b".parse::<ApiUrl>().is_err());
            let scheme = match scheme {
                UrlScheme::Https => "https",
                UrlScheme::Http => "http",
                UrlScheme::Ftp => "ftp",
            };
            let (host, loopback) = match host {
                UrlHost::Public => ("api.github.com", false),
                UrlHost::Localhost => ("localhost", true),
                UrlHost::LoopbackV4 => ("127.0.0.1", true),
                UrlHost::LoopbackV6 => ("[::1]", true),
                UrlHost::Private => ("10.0.0.1", false),
            };
            let read = format!("{scheme}://{host}:8080/api").parse::<ApiUrl>();
            assert_eq!(
                read.is_ok(),
                scheme == "https" || (scheme == "http" && loopback)
            );
        });
}
