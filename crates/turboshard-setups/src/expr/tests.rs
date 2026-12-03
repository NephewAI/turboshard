//! Properties of expression evaluation by the Node helper.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use bolero::check;
use serde_json::Value;

use super::expr_client::HelperMode;
use super::{ExprClient, ExprContext, ExprError};
use crate::setup_contexts::ExpressionHelper;
use crate::tests::support::{
    BlockingRuntime, CaseBudget, CaseCount, find_expression_helper,
};

mod fixture;
mod hashing;
mod support;

use fixture::DocsFile;
use support::ServedHelper;

#[tokio::test(flavor = "multi_thread")]
async fn documented_examples_evaluate_to_the_documented_values() {
    let docs = DocsFile::read_bundled_docs().ok();
    let contexts = docs.as_ref().map_or(Value::Null, |d| d.contexts.clone());
    let base = AssertUnwindSafe(ServedHelper::build_context(contexts));
    let count = docs.as_ref().map_or(0, |d| d.cases.len());
    check!()
        .with_generator(0..count)
        .exhaustive()
        .for_each(|index| {
            let case = docs.as_ref().and_then(|d| d.cases.get(*index));
            let actual = case.map(|c| {
                BlockingRuntime::block_on_future(c.answer_under(&base))
            });
            let note = case.and_then(|c| c.note.as_deref()).unwrap_or_default();
            let want = case.map(|c| c.result.clone());
            assert_eq!(actual.flatten().or(Some(Value::Null)), want, "{note}");
        });
}

/// How many cases the properties below run.
static ROUND_TRIPS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn text_without_expressions_interpolates_to_itself() {
    let cx = AssertUnwindSafe(ServedHelper::build_context(Value::Null));
    check!().with_type::<String>().for_each(|text| {
        let plain = text.replace("${{", "");
        let back = ROUND_TRIPS.try_spend_case().then(|| {
            BlockingRuntime::block_on_future(
                cx.ask_helper::<String>(HelperMode::Interpolate, &plain),
            )
        });
        assert!(back.is_none_or(|text| text.ok().as_ref() == Some(&plain)));
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_expression_is_replaced_by_its_text_between_the_rest() {
    let cx = AssertUnwindSafe(ServedHelper::build_context(Value::Null));
    check!()
        .with_type::<(String, String, String)>()
        .for_each(|(a, b, c)| {
            let (a, c) = (a.replace("${{", ""), c.replace("${{", ""));
            let text = format!("{a}${{{{ '{}' }}}}{c}", b.replace('\'', "''"));
            let out = ROUND_TRIPS.try_spend_case().then(|| {
                BlockingRuntime::block_on_future(
                    cx.ask_helper::<String>(HelperMode::Interpolate, &text),
                )
            });
            let want = format!("{a}{b}{c}");
            assert!(out.is_none_or(|got| got.ok().as_ref() == Some(&want)));
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_or_dead_helper_is_an_error() {
    let dead = ExpressionHelper {
        node: "true".into(),
        ..find_expression_helper()
    };
    check!()
        .with_generator(0_u8..2)
        .exhaustive()
        .for_each(|dead_one| {
            let helper = (*dead_one == 1).then(|| dead.clone());
            let cx = ExprContext {
                client: Arc::new(ExprClient::new(helper)),
                ..ServedHelper::build_context(Value::Null)
            };
            let asked =
                BlockingRuntime::block_on_future(cx.evaluate_condition("true"));
            assert!(matches!(asked, Err(ExprError::Helper { .. })));
        });
}
