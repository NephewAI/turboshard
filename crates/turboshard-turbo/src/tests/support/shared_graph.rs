//! The shared-walk graph of a written workspace.

use crate::graph::{GraphWalk, LoadedGraph};

use super::test_failure::TestFailure;
use super::written_workspace::WrittenWorkspace;

impl WrittenWorkspace {
    /// The graph of the workspace root, on the shared walk.
    pub(crate) async fn load_shared_graph(
        &self,
    ) -> Result<LoadedGraph, TestFailure> {
        self.load_graph(&self.root_dir(), GraphWalk::Shared).await
    }
}
