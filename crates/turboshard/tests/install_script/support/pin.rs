//! A pin in the repository's package.json.

/// A pin in the repository's package.json.
#[derive(Debug, Clone, Copy)]
pub enum Pin {
    /// A turbo version with a build.
    Built,
    /// An exact turbo version no build exists for.
    Unbuilt,
    /// A range, which names no exact turbo.
    Range,
    /// No turbo dependency at all.
    Absent,
}

/// What a pin writes, the turbo that runs, and the mismatch it is told.
pub struct Resolved {
    /// The package.json dependency, if any.
    pub written: Option<&'static str>,
    /// The turbo version of the build that should run.
    pub runs: &'static str,
    /// `TURBOSHARD_NO_MATCHING_BUILD`, if it should be set.
    pub mismatch: Option<&'static str>,
}

impl Pin {
    /// What this pin leads to, given the version a built pin names.
    pub fn resolve(self, built: &'static str) -> Resolved {
        let newest = "2.11.13";
        match self {
            Self::Built => Resolved {
                written: Some(built),
                runs: built,
                mismatch: None,
            },
            Self::Unbuilt => Resolved {
                written: Some("2.11.99"),
                runs: newest,
                mismatch: Some("2.11.99"),
            },
            Self::Range => Resolved {
                written: Some("^2.11.0"),
                runs: newest,
                mismatch: Some("range"),
            },
            Self::Absent => Resolved {
                written: None,
                runs: newest,
                mismatch: Some("range"),
            },
        }
    }
}
