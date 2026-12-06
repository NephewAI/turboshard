//! The choices that shape a generated turbo.json.

use bolero_generator::TypeGenerator;

/// Which kind of tag the planner refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in super::super) enum TagKind {
    /// `needs:`.
    Needs,
    /// `pool:`.
    Pool,
    /// `env:`.
    Env,
}

/// Where the task's tag is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(in super::super) enum TagHome {
    /// In the package's own turbo.json.
    Own,
    /// In the root's, which the package's extends.
    Root,
}

/// Text that holds the tag's literal but doesn't write the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TagDecoy {
    /// Nothing.
    None,
    /// A line comment.
    Line,
    /// A block comment over three lines.
    Block,
    /// A description holding the literal.
    Description,
    /// Another task's tags holding the literal.
    OtherTask,
}

/// Which task's tags hold the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum PlacedTag {
    /// The refused task's own.
    Task,
    /// Another task's, the one place the literal is.
    Elsewhere,
}

/// The file's extension.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TagExtension {
    /// `turbo.json`.
    Json,
    /// `turbo.jsonc`.
    Jsonc,
}
