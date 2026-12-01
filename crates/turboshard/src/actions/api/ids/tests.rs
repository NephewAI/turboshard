//! Properties of the names and addresses the API takes.

use bolero::{TypeGenerator, check};

use super::ApiUrl;

/// How an address starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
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

impl UrlScheme {
    /// The scheme's text.
    const fn spell_scheme(self) -> &'static str {
        match self {
            Self::Https => "https",
            Self::Http => "http",
            Self::Ftp => "ftp",
        }
    }
}

impl UrlScheme {
    /// An address of the scheme and host.
    fn spell_address(self, host: UrlHost) -> String {
        format!("{}://{}:8080/api", self.spell_scheme(), host.spell_host().0)
    }
}

impl UrlHost {
    /// The host's text, and whether it is this machine.
    const fn spell_host(self) -> (&'static str, bool) {
        match self {
            Self::Public => ("api.github.com", false),
            Self::Localhost => ("localhost", true),
            Self::LoopbackV4 => ("127.0.0.1", true),
            Self::LoopbackV6 => ("[::1]", true),
            Self::Private => ("10.0.0.1", false),
        }
    }
}

#[test]
fn an_api_address_is_https_or_http_to_this_machine_only() {
    check!()
        .with_type::<(UrlScheme, UrlHost)>()
        .exhaustive()
        .for_each(|(scheme, host)| {
            assert!("mailto:a@b".parse::<ApiUrl>().is_err());
            let loopback = host.spell_host().1;
            let read = scheme.spell_address(*host).parse::<ApiUrl>();
            let secure = *scheme == UrlScheme::Https;
            let local = *scheme == UrlScheme::Http && loopback;
            assert_eq!(read.is_ok(), secure || local);
        });
}

#[test]
fn a_refused_address_is_named_in_the_refusal() {
    check!()
        .with_type::<(UrlScheme, UrlHost)>()
        .exhaustive()
        .for_each(|(scheme, host)| {
            let address = scheme.spell_address(*host);
            let refusal = address.parse::<ApiUrl>().err();
            let shown = refusal.map(|error| error.to_string());
            assert!(shown.is_none_or(|text| text.contains(&address)));
        });
}
