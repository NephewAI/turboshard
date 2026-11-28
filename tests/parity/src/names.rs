//! The vocabulary generated paths are built from.

use bolero_generator::TypeGenerator;

/// A directory name from a small vocabulary that collides on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum DirSegment {
    /// `src`
    Src,
    /// `lib`
    Lib,
    /// `dist`
    Dist,
    /// `.hidden`
    Hidden,
    /// `nested`
    Nested,
    /// `node_modules`
    Modules,
    /// `日本語`
    Unicode,
    /// `has space`
    Spaced,
}

impl DirSegment {
    /// The directory's name.
    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            Self::Src => "src",
            Self::Lib => "lib",
            Self::Dist => "dist",
            Self::Hidden => ".hidden",
            Self::Nested => "nested",
            Self::Modules => "node_modules",
            Self::Unicode => "日本語",
            Self::Spaced => "has space",
        }
    }
}

/// A file name from a small vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum FileLeaf {
    /// `index.ts`
    Index,
    /// `Upper.ts`
    Upper,
    /// `main.js`
    Main,
    /// `package.json`, which makes its directory a nested package
    Manifest,
    /// `.env.local`
    Env,
    /// `.dotfile`
    Dotfile,
    /// `файл.ts`
    Unicode,
    /// `data.json`
    Data,
}

impl FileLeaf {
    /// The file's name.
    pub(crate) fn file_name(self) -> &'static str {
        match self {
            Self::Index => "index.ts",
            Self::Upper => "Upper.ts",
            Self::Main => "main.js",
            Self::Manifest => "package.json",
            Self::Env => ".env.local",
            Self::Dotfile => ".dotfile",
            Self::Unicode => "файл.ts",
            Self::Data => "data.json",
        }
    }
}
