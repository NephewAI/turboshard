//! How large an answer a request reads.

use bytes::Bytes;
use http_body_util::BodyExt;
use http_body_util::combinators::BoxBody;

use super::BodyError;

/// The largest answer a call reads, zipballs aside.
const API_LIMIT: usize = 8 * 1024 * 1024;

/// The largest zipball a download reads.
const ZIPBALL_LIMIT: usize = 512 * 1024 * 1024;

/// How large an answer a request reads.
#[derive(Debug, Clone, Copy)]
pub(super) enum Limit {
    /// A JSON answer.
    Api,
    /// A repository archive.
    Zipball,
}

impl Limit {
    /// Reads `body` whole, or fails once it passes the limit.
    pub(super) async fn read(
        self,
        mut body: BoxBody<Bytes, octocrab::Error>,
    ) -> Result<Bytes, BodyError> {
        let mut held = Vec::new();
        while let Some(frame) = body.frame().await {
            let frame = frame.map_err(BodyError::Read)?;
            let Some(data) = frame.data_ref() else {
                continue;
            };
            if held.len().saturating_add(data.len()) > self.bytes() {
                return Err(BodyError::TooLarge);
            }
            held.extend_from_slice(data);
        }
        Ok(Bytes::from(held))
    }

    /// The most bytes the answer may hold.
    pub(super) fn bytes(self) -> usize {
        match self {
            Self::Api => API_LIMIT,
            Self::Zipball => ZIPBALL_LIMIT,
        }
    }
}
