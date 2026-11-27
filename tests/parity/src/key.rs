//! Input keys: the globs one task lists as its inputs.

use bolero_generator::TypeGenerator;

/// One input glob, from the shapes turbo's users write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Pattern {
    /// `src/**`
    SourceTree,
    /// `**/*.ts`
    EveryTs,
    /// `**/*.{ts,js}`
    EveryTsOrJs,
    /// `src/**/*.ts`
    SourceTs,
    /// `dist/**`
    DistTree,
    /// `.*`
    Dotfiles,
    /// `.hidden/**`
    HiddenTree,
    /// `.env*`
    EnvFiles,
    /// `日本語/**`
    UnicodeTree,
    /// `has space/*`
    SpacedChildren,
    /// `*`
    Children,
    /// `package.json`
    Manifest,
    /// `src/index.ts`
    IndexFile,
    /// `nested/**`
    NestedTree,
    /// `**/[a-z]*.ts`
    LowerTs,
    /// `lib`
    LibDirectory,
    /// `src/*/index.ts`
    ShallowIndex,
    /// `**/node_modules/**`
    ModulesTree,
    /// `$TURBO_ROOT$/shared/**`
    RootShared,
    /// `../b/src/**`
    SiblingSource,
    /// `package.json/**`: a file as the walk root
    ManifestTree,
    /// `package.json/x`: a path below a file
    ManifestChild,
    /// `src/index.ts/**`: a file the config inputs don't add as the walk root
    IndexFileTree,
    /// `src/index.ts/x`: a path below such a file
    IndexFileChild,
    /// `**`
    Everything,
}

impl Pattern {
    /// The glob as it appears in turbo.json.
    pub fn glob(self) -> &'static str {
        match self {
            Self::SourceTree => "src/**",
            Self::EveryTs => "**/*.ts",
            Self::EveryTsOrJs => "**/*.{ts,js}",
            Self::SourceTs => "src/**/*.ts",
            Self::DistTree => "dist/**",
            Self::Dotfiles => ".*",
            Self::HiddenTree => ".hidden/**",
            Self::EnvFiles => ".env*",
            Self::UnicodeTree => "日本語/**",
            Self::SpacedChildren => "has space/*",
            Self::Children => "*",
            Self::Manifest => "package.json",
            Self::IndexFile => "src/index.ts",
            Self::NestedTree => "nested/**",
            Self::LowerTs => "**/[a-z]*.ts",
            Self::LibDirectory => "lib",
            Self::ShallowIndex => "src/*/index.ts",
            Self::ModulesTree => "**/node_modules/**",
            Self::RootShared => "$TURBO_ROOT$/shared/**",
            Self::SiblingSource => "../b/src/**",
            Self::ManifestTree => "package.json/**",
            Self::ManifestChild => "package.json/x",
            Self::IndexFileTree => "src/index.ts/**",
            Self::IndexFileChild => "src/index.ts/x",
            Self::Everything => "**",
        }
    }
}

/// How many includes and excludes a key has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Shape {
    /// One include.
    Single,
    /// Two includes.
    Pair,
    /// One include and one exclude.
    WithNegation,
    /// Two includes and one exclude.
    PairWithNegation,
}

/// The inputs of one task: includes, then `!`-negations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct InputKey {
    /// The first include.
    pub first: Pattern,
    /// The second include, when the shape has one.
    pub second: Pattern,
    /// The negated glob, when the shape has one.
    pub negated: Pattern,
    /// How many of the three count.
    pub shape: Shape,
}

impl InputKey {
    /// The globs as turbo.json lists them, negations last.
    pub fn globs(&self) -> Vec<String> {
        let mut globs = vec![self.first.glob().to_owned()];
        if matches!(self.shape, Shape::Pair | Shape::PairWithNegation) {
            globs.push(self.second.glob().to_owned());
        }
        if matches!(self.shape, Shape::WithNegation | Shape::PairWithNegation) {
            globs.push(format!("!{}", self.negated.glob()));
        }
        globs
    }

    /// Whether a glob in the key walks from a file, which the disk answers.
    pub fn walks_below_a_file(&self) -> bool {
        let (pair, negated) = (
            matches!(self.shape, Shape::Pair | Shape::PairWithNegation),
            matches!(self.shape, Shape::WithNegation | Shape::PairWithNegation),
        );
        let below = |pattern: Pattern| {
            matches!(
                pattern,
                Pattern::ManifestTree
                    | Pattern::ManifestChild
                    | Pattern::IndexFileTree
                    | Pattern::IndexFileChild
            )
        };
        below(self.first)
            || (pair && below(self.second))
            || (negated && below(self.negated))
    }

    /// A key of one include.
    pub fn of(pattern: Pattern) -> Self {
        Self {
            first: pattern,
            second: pattern,
            negated: pattern,
            shape: Shape::Single,
        }
    }

    /// A key of one include and one negation.
    pub fn without(include: Pattern, negated: Pattern) -> Self {
        Self {
            first: include,
            second: include,
            negated,
            shape: Shape::WithNegation,
        }
    }
}

impl std::fmt::Display for InputKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.globs())
    }
}

impl Pattern {
    /// Every pattern.
    pub const ALL: [Pattern; 21] = [
        Self::SourceTree,
        Self::EveryTs,
        Self::EveryTsOrJs,
        Self::SourceTs,
        Self::DistTree,
        Self::Dotfiles,
        Self::HiddenTree,
        Self::EnvFiles,
        Self::UnicodeTree,
        Self::SpacedChildren,
        Self::Children,
        Self::Manifest,
        Self::IndexFile,
        Self::NestedTree,
        Self::LowerTs,
        Self::LibDirectory,
        Self::ShallowIndex,
        Self::ModulesTree,
        Self::RootShared,
        Self::SiblingSource,
        Self::Everything,
    ];

    /// The patterns that walk from a file, each tried alone.
    pub const FILE_ROOTS: [Pattern; 4] = [
        Self::ManifestTree,
        Self::ManifestChild,
        Self::IndexFileTree,
        Self::IndexFileChild,
    ];
}

impl InputKey {
    /// Every pattern alone, and the two broadest ones minus every pattern.
    pub fn battery() -> Vec<InputKey> {
        let mut keys: Vec<InputKey> =
            Pattern::ALL.iter().copied().map(Self::of).collect();
        keys.extend(Pattern::FILE_ROOTS.iter().copied().map(Self::of));
        for negated in Pattern::ALL {
            keys.push(Self::without(Pattern::Everything, negated));
            keys.push(Self::without(Pattern::EveryTs, negated));
        }
        keys
    }
}
