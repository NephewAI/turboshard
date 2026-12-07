//! The choices that shape a generated `turbo.json` with a refused tag.

use bolero_generator::TypeGenerator;

/// The kind of tag that the planner refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in super::super) enum TagKind {
    /// A `needs:` tag.
    Needs,
    /// A `pool:` tag.
    Pool,
    /// An `env:` tag.
    Env,
}

/// Where the task's tag is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in super::super) enum TagHome {
    /// In the package's own `turbo.json`.
    Own,
    /// In the root's `turbo.json`, which the package's file extends.
    Root,
}

/// Text that holds the tag's literal but does not write the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TagDecoy {
    /// No such text.
    None,
    /// A line comment.
    Line,
    /// A block comment over three lines.
    Block,
    /// A description that holds the literal.
    Description,
    /// The tags of another task that hold the literal.
    OtherTask,
}

/// The task whose tags hold the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum PlacedTag {
    /// The tags of the refused task itself.
    Task,
    /// The tags of another task, which is the only place the literal appears.
    Elsewhere,
}

/// The extension of the file.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TagExtension {
    /// The file is `turbo.json`.
    Json,
    /// The file is `turbo.jsonc`.
    Jsonc,
}
