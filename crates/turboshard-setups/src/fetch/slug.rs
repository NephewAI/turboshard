//! This module holds the repository owner, name and slug types, which are
//! checked when they are built so they are safe as path segments.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// Declares name types that accept what GitHub allows: letters, digits, `-`,
/// `_` and `.`.
macro_rules! checked_names {
    ($($(#[$meta:meta])* $name:ident;)*) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl FromStr for $name {
            type Err = NameError;

            fn from_str(text: &str) -> Result<Self, NameError> {
                let allowed =
                    |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
                let dots = text.chars().all(|c| c == '.');
                if text.is_empty() || dots || !text.chars().all(allowed) {
                    return Err(NameError(text.to_owned()));
                }
                Ok(Self(text.to_owned()))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str(&self.0)
            }
        }
    )*};
}

checked_names! {
    /// # Repository Owner Name
    ///
    /// A user or organization that owns repositories, such as `nephewai`.
    RepoOwner;
    /// # Repository Name
    ///
    /// The name of a repository without its owner, such as `turboshard`.
    RepoName;
}

/// # Invalid GitHub Name Error
///
/// An owner or repository name that is empty, only dots, or holds a character
/// that GitHub does not allow.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("`{0}` isn't a GitHub name: use letters, digits, `-`, `_` and `.`")]
pub struct NameError(String);

/// # Repository Slug
///
/// The owner and name of a repository, written as `owner/name`.
///
/// # Examples
///
/// ```
/// use turboshard_setups::RepoSlug;
///
/// let slug: RepoSlug = "nephewai/turboshard".parse().unwrap();
/// assert_eq!(slug.owner.to_string(), "nephewai");
/// assert!("../..".parse::<RepoSlug>().is_err());
/// assert!("turboshard".parse::<RepoSlug>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// The owner of the repository.
pub struct RepoSlug {
    /// Who owns the repository.
    pub owner: RepoOwner,
    /// The name of the repository, without its owner.
    pub name: RepoName,
}

/// # Invalid Repository Slug Error
///
/// Text that does not read as `owner/name`.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("a repository is `owner/name`, not `{0}`")]
pub struct SlugError(String);

impl FromStr for RepoSlug {
    type Err = SlugError;

    fn from_str(text: &str) -> Result<Self, SlugError> {
        let bad = || SlugError(text.to_owned());
        let (owner, name) = text.split_once('/').ok_or_else(bad)?;
        Ok(Self {
            owner: owner.parse().map_err(|_| bad())?,
            name: name.parse().map_err(|_| bad())?,
        })
    }
}

impl fmt::Display for RepoSlug {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}/{}", self.owner, self.name)
    }
}
