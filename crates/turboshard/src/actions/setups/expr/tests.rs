//! Properties of the expression evaluator.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::*;

mod escape;
mod fixture;
mod parts;
mod support;
mod values;
mod workspace;

use support::Docs;
use workspace::Workspace;

#[test]
fn documented_examples_evaluate_to_the_documented_values() {
    let docs = Docs::load();
    check!()
        .with_generator(0..docs.len())
        .exhaustive()
        .for_each(|index| {
            let Some(case) = docs.case(*index) else {
                return;
            };
            let value = case.actual(docs.context());
            assert_eq!(value, case.expected(), "{}", case.expr);
        });
}

#[test]
fn numbers_print_and_read_back() {
    check!().with_type::<f64>().for_each(|number| {
        if number.is_finite() {
            let text = Value::Number(*number).render();
            let back = Value::Text(text).number();
            assert!(back.total_cmp(number).is_eq());
        }
    });
}

#[test]
fn text_without_expressions_interpolates_to_itself() {
    check!().with_type::<String>().for_each(|text| {
        let plain = text.replace("${{", "");
        assert_eq!(
            Docs::empty().interpolate(&plain).ok().as_deref(),
            Some(plain.as_str())
        );
    });
}

#[test]
fn an_expression_is_replaced_by_its_text_between_the_rest() {
    check!()
        .with_type::<(String, String, String)>()
        .for_each(|(a, b, c)| {
            let quote = |s: &String| s.replace('\'', "''");
            let (a, c) = (a.replace("${{", ""), c.replace("${{", ""));
            let text = format!("{a}${{{{ '{}' }}}}{c}", quote(b));
            assert_eq!(
                Docs::empty().interpolate(&text).ok(),
                Some(format!("{a}{b}{c}"))
            );
        });
}

#[test]
fn comparison_is_symmetric_and_negation_is_its_complement() {
    check!()
        .with_type::<(f64, String)>()
        .for_each(|(number, text)| {
            let a = Value::Number(*number);
            let b = Value::Text(text.clone());
            assert_eq!(a.loosely_equals(&b), b.loosely_equals(&a));
            assert_ne!(a.truthy(), Value::Bool(!a.truthy()).truthy());
        });
}

#[test]
fn an_unclosed_expression_is_an_error_and_a_secret_is_unavailable() {
    check!().with_type::<String>().for_each(|text| {
        let open = format!("${{{{ {}", text.replace("}}", ""));
        assert!(matches!(
            Docs::empty().interpolate(&open),
            Err(ExprError::Unclosed { .. })
        ));
        let reads = Docs::empty().evaluate("secrets.TOKEN");
        assert!(matches!(reads, Err(ExprError::Unavailable { .. })));
    });
}

/// How many cases the property below runs.
static HASHES: Budget = Budget::of(Cases::PLENTY);

#[test]
fn hash_files_is_stable_order_free_and_empty_without_matches() {
    check!()
        .with_type::<Vec<(u8, Vec<u8>)>>()
        .for_each(|files| {
            if !HASHES.spend() {
                return Ok(());
            }
            let dir = Workspace::with(files)?;
            let all = dir.hash(&["**/*.txt"]);
            assert_eq!(all, dir.hash(&["**/*.txt", "./**/*.txt"]));
            assert_eq!(dir.hash(&["**/*.nothing"]), "");
            assert_eq!(all.is_empty(), files.is_empty());
            Ok::<_, std::io::Error>(())
        });
}
