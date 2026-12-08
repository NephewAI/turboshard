//! The validated address of GitHub's API, which refuses plain HTTP so a token
//! never travels in the clear.

use std::fmt;
use std::str::FromStr;

use http::Uri;
use http::uri::InvalidUri;
use thiserror::Error;
use url::Url;

/// # GitHub API Address
///
/// The address of GitHub's REST API or of a GitHub Enterprise server's. It is
/// always `https`, except for a loopback host that tests use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiUrl(Url);

/// # Insecure API Address
///
/// An API address that is not `https`, which the error message shows to the
/// user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsecureUrl(Url);

impl fmt::Display for InsecureUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// # API Address Error
///
/// The reasons that an address cannot carry a token to the API.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ApiUrlError {
    /// The text is not a URL.
    #[error(transparent)]
    Parse(#[from] url::ParseError),
    /// The address uses plain HTTP to a host that is not this machine.
    #[error("`{0}` isn't https, so a token would travel in the clear")]
    Insecure(InsecureUrl),
}

impl FromStr for ApiUrl {
    type Err = ApiUrlError;

    /// Reads an `https` address, or an `http` address on a loopback host.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::ApiUrl;
    ///
    /// assert!("https://api.github.com".parse::<ApiUrl>().is_ok());
    /// assert!("http://127.0.0.1:8080".parse::<ApiUrl>().is_ok());
    /// let insecure = "http://api.github.com".parse::<ApiUrl>();
    /// assert!(insecure.is_err_and(|e| e.to_string().contains("isn't https")));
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
            Err(ApiUrlError::Insecure(InsecureUrl(url)))
        }
    }
}

impl TryFrom<&ApiUrl> for Uri {
    type Error = InvalidUri;

    fn try_from(url: &ApiUrl) -> Result<Self, InvalidUri> {
        Self::try_from(url.0.as_str())
    }
}

#[cfg(test)]
mod api_url_tests;
