//! The generated workspaces that tests write to disk and edit.

pub(crate) mod fixture_package;
pub(crate) mod fixture_workspace;
pub(crate) mod place_kind;
pub(crate) mod root_files;
pub(crate) mod script_kind;
pub(crate) mod tag_kind;
pub(crate) mod workspace_edit;
pub(crate) mod written_workspace;

pub(crate) use fixture_workspace::FixtureWorkspace;
pub(crate) use place_kind::PlaceKind;
pub(crate) use root_files::write_root_files;
pub(crate) use workspace_edit::WorkspaceEdit;
pub(crate) use written_workspace::WrittenWorkspace;
