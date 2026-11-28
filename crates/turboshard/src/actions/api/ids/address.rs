//! The address of the API, which a token travels to.

use std::str::FromStr;

use http::Uri;
use http::uri::InvalidUri;
use thiserror::Error;
use url::Url;

/// The address of GitHub's REST API, or of an Enterprise server's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiUrl(Url);

/// Why an API address can't carry a token.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ApiUrlError {
    /// Not a URL.
    #[error(transparent)]
    Parse(#[from] url::ParseError),
    /// Plain HTTP to a host that isn't this machine.
    #[error("`{0}` isn't https, so a token would travel in the clear")]
    Insecure(Url),
}

impl FromStr for ApiUrl {
    type Err = ApiUrlError;

    /// Reads an `https` address, or an `http` one on a loopback host.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::api::ApiUrl;
    ///
    /// assert!("https://api.github.com".parse::<ApiUrl>().is_ok());
    /// assert!("http://127.0.0.1:8080".parse::<ApiUrl>().is_ok());
    /// assert!("http://api.github.com".parse::<ApiUrl>().is_err());
    /// ```
    fn from_str(text: &str) -> Result<Self, ApiUrlError> {
        let url: Url = text.parse()?;
        let loopback = match url.host() {
            Some(url::Host::Domain(name)) => name == "localhost",
            Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
            Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
            None => false,
        };
        if url.scheme() == "https" || (url.scheme() == "http" && loopback) {
            Ok(Self(url))
        } else {
            Err(ApiUrlError::Insecure(url))
        }
    }
}

impl TryFrom<&ApiUrl> for Uri {
    type Error = InvalidUri;

    fn try_from(url: &ApiUrl) -> Result<Self, InvalidUri> {
        Self::try_from(url.0.as_str())
    }
}
