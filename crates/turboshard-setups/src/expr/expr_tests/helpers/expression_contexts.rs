//! This module holds a context that a real helper serves and the files that
//! `hashFiles` reads.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::InvalidSetupError;
use crate::expr::client::HelperMode;
use crate::expr::{ConditionStatus, ExprClient, ExprContext};
use crate::lib_tests::helpers::find_expression_helper;

/// A file name paired with its bytes.
type NamedFile = (String, Vec<u8>);

/// A file number paired with its bytes.
pub(crate) type WrittenFile = (u8, Vec<u8>);

impl ExprContext {
    /// Builds a context over `contexts` that a fresh Node helper serves.
    pub(crate) fn build_served(contexts: Value) -> Self {
        Self {
            contexts,
            status: ConditionStatus::Success,
            workspace: ".".into(),
            client: Arc::new(ExprClient::new(Some(find_expression_helper()))),
        }
    }
}

/// A workspace with a file outside it, and the hash that `hashFiles` should
/// return for it.
pub(crate) struct HashWorkspace {
    /// The directory that holds the workspace and the outside file.
    pub(crate) root: tempfile::TempDir,
    /// The files that were written, by name.
    names: BTreeSet<NamedFile>,
}

impl HashWorkspace {
    /// Writes `written` as `<n>.txt` files, where the last write of a repeated
    /// `n` wins.
    pub(crate) fn write_files(written: &[WrittenFile]) -> io::Result<Self> {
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

    /// Returns the SHA-256 of each file in name order, then of those digests.
    pub(crate) fn expected_hash(&self) -> String {
        let digests = self.names.iter().map(|(_, bytes)| Sha256::digest(bytes));
        let all = digests.fold(Sha256::new(), Digest::chain_update);
        if self.names.is_empty() {
            String::new()
        } else {
            format!("{:x}", all.finalize())
        }
    }

    /// Writes `bytes` to a dotfile in the workspace.
    pub(crate) fn write_dotfile(&self, bytes: &[u8]) -> io::Result<()> {
        std::fs::write(self.root.path().join("work/.dot"), bytes)
    }

    /// Builds a context whose `hashFiles` looks in the workspace.
    pub(crate) fn workspace_context(&self) -> ExprContext {
        ExprContext {
            workspace: self.root.path().canonicalize().unwrap().join("work"),
            ..ExprContext::build_served(Value::Null)
        }
    }
}

impl ExprContext {
    /// Evaluates an expression and reads its value back through `toJSON`.
    pub(crate) async fn evaluate_value<T: DeserializeOwned>(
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
