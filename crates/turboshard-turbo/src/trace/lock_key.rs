//! Reads a package's name and version out of a lockfile key.

/// A lockfile key without its leading slash and its peer suffix, such as
/// `react@18.2.0`, or `react/18.2.0_x@1` in the older form.
pub(super) struct LockKey<'a>(&'a str);

impl<'a> LockKey<'a> {
    /// Drops the leading slash and everything from the first parenthesis.
    pub(super) fn strip_peers(key: &'a str) -> Self {
        let bare = key.strip_prefix('/').unwrap_or(key);
        Self(bare.split('(').next().unwrap_or(bare))
    }

    /// Splits `react/18.2.0_x@1` into the name and the version before the
    /// peer suffix.
    pub(super) fn split_older_form(&self) -> Option<(&'a str, &'a str)> {
        let (name, version) = self.0.rsplit_once('/')?;
        let digit = version.starts_with(|ch: char| ch.is_ascii_digit());
        let plain = !name.chars().skip(1).any(|ch| ch == '@');
        (digit && plain).then_some(())?;
        Some((name, version.split('_').next()?))
    }

    /// Splits `react@18.2.0` at the `@` that is not a scope's.
    pub(super) fn split_current_form(&self) -> Option<(&'a str, &'a str)> {
        let (at, _) =
            self.0.char_indices().skip(1).find(|(_, ch)| *ch == '@')?;
        Some((self.0.get(..at)?, self.0.get(at.saturating_add(1)..)?))
    }
}
