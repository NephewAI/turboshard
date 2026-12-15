//! The [`GroupEntries`] type: one group's matrix entries, cut down to fit the
//! output limit.

use super::MatrixBytes;
use crate::error::PlanError;
use crate::shards::matrix::MatrixEntry;

/// The entries of one job group's matrix.
pub(super) struct GroupEntries(pub(super) Vec<MatrixEntry>);

impl GroupEntries {
    /// Returns the entries whole when they fit the limit. Otherwise it drops
    /// their hashes, and when that is not enough their sparse-checkout
    /// patterns too.
    pub(super) fn fit_within(
        self,
        limit: MatrixBytes,
    ) -> Result<Vec<MatrixEntry>, PlanError> {
        let hashless: Vec<MatrixEntry> =
            self.0.iter().map(MatrixEntry::without_hashes).collect();
        let sizes = [Self::measure(&self.0)?, Self::measure(&hashless)?];
        let [whole_size, hashless_size] = sizes;
        Ok(if whole_size <= limit.0 {
            self.0
        } else if hashless_size <= limit.0 {
            hashless
        } else {
            hashless.iter().map(MatrixEntry::without_sparse).collect()
        })
    }

    /// Returns the size of the entries as JSON, in bytes.
    fn measure(entries: &[MatrixEntry]) -> Result<usize, PlanError> {
        serde_json::to_vec(entries)
            .map(|json| json.len())
            .map_err(|error| PlanError::Json(error.to_string()))
    }
}
