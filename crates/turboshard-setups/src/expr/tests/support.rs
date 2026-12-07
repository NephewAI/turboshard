//! A context served by a real helper, and the files `hashFiles` reads.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::InvalidSetupError;
use crate::expr::expr_client::HelperMode;
use crate::expr::{ConditionStatus, ExprClient, ExprContext};
use crate::tests::support::find_expression_helper;

/// A file name with its bytes.
type NamedFile = (String, Vec<u8>);

/// A file number with its bytes.
pub(super) type WrittenFile = (u8, Vec<u8>);

impl ExprContext {
    /// A context over `contexts`, served by a fresh Node helper.
    pub(super) fn build_served(contexts: Value) -> Self {
        Self {
            contexts,
            status: ConditionStatus::Success,
            workspace: ".".into(),
            client: Arc::new(ExprClient::new(Some(find_expression_helper()))),
        }
    }
}

/// A workspace with an outside file beside it, and what its hash should be.
pub(super) struct HashWorkspace {
    /// Holds the workspace and the outside file.
    pub(super) root: tempfile::TempDir,
    /// The files written, by name.
    names: BTreeSet<NamedFile>,
}

impl HashWorkspace {
    /// Writes `written` as `<n>.txt` files, the last of a repeated `n` winning.
    pub(super) fn write_files(written: &[WrittenFile]) -> io::Result<Self> {
        let root = tempfile::tempdir()?;
        std::fs::create_dir(root.path().join("work"))?;
        std::fs::write(root.path().join("outside.txt"), b"outside")?;
        let last: BTreeMap<u8, &Vec<u8>> =
            written.iter().map(|(n, bytes)| (*n, bytes)).collect();
        let names: BTreeSet<_> = last
            .iter()
            .map(|(n, bytes)| (format!("{n}.txt"), (*bytes).clone()))
            .collect();
        names.iter().try_for_each(|(name, bytes)| {
            std::fs::write(root.path().join("work").join(name), bytes)
        })?;
        Ok(Self { root, names })
    }

    /// A SHA-256 of each file in name order, then of those digests.
    pub(super) fn expected_hash(&self) -> String {
        let digests = self.names.iter().map(|(_, bytes)| Sha256::digest(bytes));
        let all = digests.fold(Sha256::new(), Digest::chain_update);
        if self.names.is_empty() {
            String::new()
        } else {
            format!("{:x}", all.finalize())
        }
    }

    /// Writes `bytes` to a dotfile in the workspace.
    pub(super) fn write_dotfile(&self, bytes: &[u8]) -> io::Result<()> {
        std::fs::write(self.root.path().join("work/.dot"), bytes)
    }

    /// A context whose `hashFiles` looks in the workspace.
    pub(super) fn workspace_context(&self) -> ExprContext {
        ExprContext {
            workspace: self.root.path().join("work"),
            ..ExprContext::build_served(Value::Null)
        }
    }
}

impl ExprContext {
    /// An expression's value, read back through `toJSON`.
    pub(super) async fn evaluate_value<T: DeserializeOwned>(
        &self,
        expr: &str,
    ) -> Result<T, InvalidSetupError> {
        let text = format!("${{{{ toJSON({expr}) }}}}");
        let json: String =
            self.ask_helper(HelperMode::Interpolate, &text).await?;
        serde_json::from_str(&json).map_err(|error| {
            InvalidSetupError::ExprHelper {
                reason: error.to_string(),
            }
        })
    }
}
