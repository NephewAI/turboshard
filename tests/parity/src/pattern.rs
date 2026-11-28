//! The input globs the corpus tries.

use bolero_generator::TypeGenerator;

/// Declares `GlobPattern`, each variant documented with the glob it stands for.
macro_rules! patterns {
    (
        plain { $($plain:ident = $plain_glob:literal,)* }
        file_roots { $($root:ident = $root_glob:literal,)* }
    ) => {
        /// One input glob, from the shapes turbo's users write.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
        pub enum GlobPattern {
            $(
                #[doc = concat!("`", $plain_glob, "`")]
                $plain,
            )*
            $(
                #[doc = concat!("`", $root_glob, "`, walking from a file")]
                $root,
            )*
        }

        impl GlobPattern {
            /// Every pattern that does not walk from a file.
            pub const ALL: &[Self] = &[$(Self::$plain),*];

            /// The patterns that walk from a file, each tried alone.
            pub const FILE_ROOTS: &[Self] = &[$(Self::$root),*];

            /// The glob as it appears in turbo.json.
            #[must_use]
            pub fn as_glob(self) -> &'static str {
                match self {
                    $(Self::$plain => $plain_glob,)*
                    $(Self::$root => $root_glob,)*
                }
            }
        }
    };
}

patterns! {
    plain {
        SourceTree = "src/**",
        EveryTs = "**/*.ts",
        EveryTsOrJs = "**/*.{ts,js}",
        SourceTs = "src/**/*.ts",
        DistTree = "dist/**",
        Dotfiles = ".*",
        HiddenTree = ".hidden/**",
        EnvFiles = ".env*",
        UnicodeTree = "日本語/**",
        SpacedChildren = "has space/*",
        Children = "*",
        Manifest = "package.json",
        IndexFile = "src/index.ts",
        NestedTree = "nested/**",
        LowerTs = "**/[a-z]*.ts",
        LibDirectory = "lib",
        ShallowIndex = "src/*/index.ts",
        ModulesTree = "**/node_modules/**",
        RootShared = "$TURBO_ROOT$/shared/**",
        SiblingSource = "../b/src/**",
        Everything = "**",
    }
    file_roots {
        ManifestTree = "package.json/**",
        ManifestChild = "package.json/x",
        IndexFileTree = "src/index.ts/**",
        IndexFileChild = "src/index.ts/x",
    }
}

impl GlobPattern {
    /// Whether the glob walks from a file, which the disk answers.
    #[must_use]
    pub fn walks_from_a_file(self) -> bool {
        Self::FILE_ROOTS.contains(&self)
    }
}
