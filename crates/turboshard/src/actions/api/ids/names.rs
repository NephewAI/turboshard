//! The names that become path segments, checked when they are built.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// Declares names GitHub allows: letters, digits, `-`, `_` and `.`, not only dots.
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

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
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
    /// A user or organization that owns repositories and runner groups.
    Owner;
    /// A repository's name, without its owner.
    RepoName;
}

/// What an owner or repository name failed to parse as.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("`{0}` isn't a GitHub name: use letters, digits, `-`, `_` and `.`")]
pub struct NameError(String);

/// A repository's owner and name.
///
/// # Examples
///
/// ```
/// use turboshard::actions::api::RepoSlug;
///
/// let slug: RepoSlug = "nephewai/turboshard".parse().unwrap();
/// assert_eq!(slug.owner.to_string(), "nephewai");
/// assert!("../..".parse::<RepoSlug>().is_err());
/// assert!("turboshard".parse::<RepoSlug>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepoSlug {
    /// Who owns the repository.
    pub owner: Owner,
    /// The repository's own name.
    pub name: RepoName,
}

/// What `owner/name` failed to parse as.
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
