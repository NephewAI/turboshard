//! One build's line in checksums.json.

use std::fmt;

use super::server::TARGETS;
use super::tools::sha256;

/// One build's line in checksums.json.
pub struct Recorded<'a> {
    /// The build's key.
    pub key: &'a str,
    /// The archive's SHA-256.
    pub gz: &'a str,
    /// The binary's SHA-256.
    pub bin: &'a str,
}

impl fmt::Display for Recorded<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { key, gz, bin } = self;
        write!(f, "  \"{key}\": {{ \"gz\": \"{gz}\", \"bin\": \"{bin}\" }}")
    }
}

impl Recorded<'_> {
    /// The lines of a newer version's builds, which no route serves.
    pub fn unserved() -> Option<Vec<String>> {
        let dummy = sha256(b"another version")?;
        let lines = TARGETS.map(|target| {
            let key = format!("2.0.0+turbo.2.99.0-{target}");
            Recorded {
                key: &key,
                gz: &dummy,
                bin: &dummy,
            }
            .to_string()
        });
        Some(lines.into())
    }
}
