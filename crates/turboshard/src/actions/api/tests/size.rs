//! A body over its limit is too large, and one at it is read.

use bolero::check;
use bolero_generator::TypeGenerator;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};

use super::support::Block;
use crate::actions::api::BodyError;
use crate::actions::api::limit::Limit as ReadLimit;

/// A body of one size against one limit.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Size {
    /// An API answer as large as the limit allows.
    ApiAtLimit,
    /// An API answer one byte over.
    ApiOver,
    /// A zipball one byte over its limit.
    ZipballOver,
}

impl Size {
    /// The limit the body is read under.
    fn limit(self) -> ReadLimit {
        match self {
            Self::ApiAtLimit | Self::ApiOver => ReadLimit::Api,
            Self::ZipballOver => ReadLimit::Zipball,
        }
    }

    /// Reads a body of this size, checking the limit's verdict.
    async fn check(self) {
        let limit = self.limit();
        let size = match self {
            Self::ApiAtLimit => limit.bytes(),
            Self::ApiOver | Self::ZipballOver => {
                limit.bytes().saturating_add(1)
            }
        };
        let body = Full::new(Bytes::from(vec![0_u8; size]))
            .map_err(|never| match never {})
            .boxed();
        let read = limit.read(body).await;
        match self {
            Self::ApiAtLimit => {
                assert_eq!(read.map(|bytes| bytes.len()).ok(), Some(size));
            }
            Self::ApiOver | Self::ZipballOver => {
                assert!(matches!(read, Err(BodyError::TooLarge)));
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_over_its_limit_is_too_large_and_one_at_it_is_read() {
    check!()
        .with_type::<Size>()
        .exhaustive()
        .for_each(|size| Block::on(size.check()));
}
