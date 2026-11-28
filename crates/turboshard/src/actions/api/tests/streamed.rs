//! Bodies with trailers, and answers past the limit over the wire.

use bolero::check;
use bytes::Bytes;
use http::HeaderMap;
use http_body_util::{BodyExt, Full};

use super::PATIENT;
use super::support::{self, Block, Case, Failure};
use crate::actions::api::limit::Limit;
use crate::actions::api::{BodyError, GitHubError, RunId};

#[tokio::test(flavor = "multi_thread")]
async fn a_trailer_frame_adds_nothing_to_the_body() {
    check!().with_type::<Vec<u8>>().for_each(|data| {
        let body = Full::new(Bytes::from(data.clone()))
            .map_err(|never| match never {})
            .with_trailers(async { Some(Ok(HeaderMap::new())) })
            .boxed();
        let read = Block::on(Limit::Api.read(body));
        assert_eq!(read.ok().as_deref(), Some(data.as_slice()));
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_past_the_limit_fails_as_too_large_without_a_retry() {
    check!()
        .with_generator(1..=3_usize)
        .exhaustive()
        .for_each(|extra| {
            Block::on(async {
                let case = Case::open()?;
                let path = case.repo("/actions/runs/7");
                let size = Limit::Api.bytes().saturating_add(*extra);
                let served = case.serve(&path, "x".repeat(size)).await;
                let github = case.github(support::TOKEN)?;
                let answer = github.workflow_run(RunId(7), PATIENT).await;
                assert!(matches!(
                    answer,
                    Err(GitHubError::Body(BodyError::TooLarge))
                ));
                assert_eq!(served.calls_async().await, 1);
                Ok::<(), Failure>(())
            })
        });
}
